#!/usr/bin/env python3
"""Recover literal registry append records from retained ARM64 instructions.

This is bounded constant propagation, not an emulator or a control-flow proof.
The output lists registration attempts; duplicate-type guards can skip appends.
"""
import hashlib
import json
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[1]
ASM = ROOT / "analysis/design/schema/assembly02/1062e52c8.assembly.json"
TARGET = ROOT / "Delta.app/Contents/MacOS/delta-app"
EXPECTED = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(4 * 1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def main():
    if digest(TARGET) != EXPECTED:
        raise SystemExit("Original executable changed")
    sections = json.loads((ROOT / "analysis/inventory/delta-app/sections.json").read_text())
    binary = TARGET.open("rb")
    registers, origins, results = {}, {}, []
    record = None

    def read_memory(address, size):
        for section in sections:
            if (section["file_offset"] and section["address"] <= address
                    and address + size <= section["address"] + section["bytes"]):
                binary.seek(section["file_offset"] + address - section["address"])
                return binary.read(size)
        return None

    def value(register):
        return 0 if register in ("xzr", "wzr") else registers.get("x" + register[1:])

    def set_register(register, constant, origin, dependencies=()):
        key = "x" + register[1:]
        support = {origin}
        for dependency in dependencies:
            support.update(origins.get("x" + dependency[1:], []))
        registers[key] = None if constant is None else constant & (
            (1 << (32 if register[0] == "w" else 64)) - 1)
        origins[key] = sorted(support)

    instructions = json.loads(ASM.read_text())["instructions"]
    start, size = 0x1062e52c8, 46004
    selected = [row for row in instructions if start <= row["address"] < start + size]
    if [row["address"] for row in selected] != list(range(start, start + size, 4)):
        raise SystemExit("Registry instruction range is incomplete or unordered")
    original = read_memory(start, size)
    if b"".join(bytes.fromhex(row["bytes"]) for row in selected) != original:
        raise SystemExit("Registry instruction bytes do not match the original executable")
    for instruction in instructions:
        mnemonic, operands = instruction["mnemonic"], instruction["operands"]
        parts = [part.strip() for part in operands.split(",")]
        address, destination = hex(instruction["address"]), parts[0] if parts else ""
        if mnemonic == "stp" and re.fullmatch(r"x\d+|xzr", parts[0]) and len(parts) >= 3:
            memory = re.fullmatch(r"\[x8(?:,\s*#(0x[0-9a-f]+))?\]", ",".join(parts[2:]))
            if memory:
                offset = int(memory[1], 0) if memory[1] else 0
                if offset == 0:
                    record = {"start": address, "fields": {}, "witnesses": {}}
                if record is not None:
                    record["fields"][offset] = [value(register) for register in parts[:2]]
                    record["witnesses"][offset] = {
                        "store": address,
                        "support": [origins.get("x" + register[1:], []) for register in parts[:2]]}
                    if offset == 0x50:
                        if all(field in record["fields"] for field in range(0, 96, 16)):
                            names = []
                            for field in (0, 16):
                                pointer, length = record["fields"][field]
                                raw = read_memory(pointer, length) if (
                                    pointer is not None and length is not None and 0 < length < 4096) else None
                                try:
                                    names.append(raw.decode("utf8") if raw else None)
                                except UnicodeError:
                                    names.append(None)
                            if all(names):
                                results.append({"persisted_name": names[0], "rust_name": names[1], **record})
                        record = None
        if mnemonic == "mov" and re.fullmatch(r"[xw]\d+", destination):
            constant = int(parts[1].lstrip("#"), 0) if parts[1].startswith("#") else value(parts[1])
            set_register(destination, constant, address, () if parts[1].startswith("#") else (parts[1],))
        elif mnemonic == "movk" and re.fullmatch(r"[xw]\d+", destination):
            shift = int(parts[2].split("#")[1], 0) if len(parts) > 2 else 0
            previous, immediate = value(destination), int(parts[1].lstrip("#"), 0)
            constant = None if previous is None else (previous & ~(0xffff << shift)) | (immediate << shift)
            set_register(destination, constant, address, (destination,))
        elif mnemonic == "adrp":
            set_register(destination, int(parts[1], 0), address)
        elif mnemonic in ("add", "sub") and re.fullmatch(r"[xw]\d+", destination):
            try:
                base, number = value(parts[1]), int(parts[2].lstrip("#"), 0)
                constant = None if base is None else base + number if mnemonic == "add" else base - number
            except (ValueError, IndexError):
                constant = None
            set_register(destination, constant, address, (parts[1],))
        elif mnemonic in ("ldr", "ldp") and re.fullmatch(r"[xw]\d+", destination):
            count = 2 if mnemonic == "ldp" else 1
            memory = re.fullmatch(r"\[(x\d+)(?:,\s*#(0x[0-9a-f]+))?\]", ",".join(parts[count:]))
            base = value(memory[1]) if memory else None
            offset = int(memory[2], 0) if memory and memory[2] else 0
            size = 4 if destination[0] == "w" else 8
            raw = read_memory(base + offset, size * count) if base is not None else None
            for index in range(count):
                constant = int.from_bytes(raw[index * size:(index + 1) * size], "little") if raw else None
                set_register(parts[index], constant, address, (memory[1],) if memory else ())
        elif mnemonic in ("bl", "blr"):
            for index in range(19):
                registers["x" + str(index)] = None
        elif re.fullmatch(r"[xw]\d+", destination) and mnemonic not in (
                "stp", "str", "strb", "stur", "cmp", "cmn", "tst", "cbz", "cbnz", "tbz", "tbnz"):
            set_register(destination, None, address)
    binary.close()
    output = {
        "warning": "Straight-line constant propagation of append blocks; not control-flow execution. "
                   "Duplicate type-key guards can skip records; this is not the live registry order.",
        "original_sha256": EXPECTED,
        "function_address": hex(start), "function_bytes": size,
        "function_sha256": hashlib.sha256(original).hexdigest(),
        "source_assembly": str(ASM.relative_to(ROOT)), "source_assembly_sha256": digest(ASM),
        "records": results}
    destination = ROOT / "analysis/design/schema/registration-candidates.json"
    destination.write_text(json.dumps(output, indent=2) + "\n")
    rust = ["// Generated literal metadata from register_all_types at 0x1062e52c8.",
            "// These are registration attempts, not the populated runtime registry.",
            "// Reproduce with tools/recover_registry.py; field/store witnesses are in",
            "// analysis/design/schema/registration-candidates.json.",
            "use super::NodeTypeDescriptor;", "", 
            "pub const REGISTRATION_ATTEMPTS: &[NodeTypeDescriptor] = &["]
    for record in results:
        fields = record["fields"]
        if any(value is None for values in fields.values() for value in values):
            raise SystemExit("Unresolved fields cannot be emitted as Rust metadata")
        rust.extend([
            f'    // Native append store {record["start"][2:]}.',
            "    NodeTypeDescriptor {",
            "        persisted_name: " + json.dumps(record["persisted_name"]) + ",",
            "        rust_name: " + json.dumps(record["rust_name"]) + ",",
            "        native_type_key: [" + ", ".join(hex(value) for value in fields[64]) + "],",
            f'        decoded_bytes: {fields[80][0]},',
            "    },"])
    rust.extend([
        "];", ""])
    rust_path = ROOT / "recovered/deltadb-core/src/schema/registrations.rs"
    rust_path.parent.mkdir(exist_ok=True)
    rust_path.write_text("\n".join(rust))
    subprocess.run(["rustfmt", "--edition", "2021", str(rust_path)], check=True)
    print(json.dumps({"records": len(results), "unique_type_keys": len({tuple(r["fields"][64]) for r in results}),
                      "unknown_fields": sum(any(x is None for x in values) for r in results
                                            for values in r["fields"].values())}))


if __name__ == "__main__":
    main()

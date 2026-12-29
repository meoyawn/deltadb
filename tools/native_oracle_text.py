#!/usr/bin/env python3
"""Verify and execute DeltaDB's original normalized_offset leaf function."""
import hashlib
import json
import pathlib
import platform
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT / "Delta.app/Contents/MacOS/delta-app"
OUT = ROOT / "analysis/design/oracle"
SHA = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"
ADDRESS = 0x10618CB04
OFFSET = 102288132
SIZE = 648


def hash_file(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            b = f.read(4 * 1024 * 1024)
            if not b:
                break
            h.update(b)
    return h.hexdigest()


def main():
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Requires arm64 macOS")
    original_hash = hash_file(SOURCE)
    if original_hash != SHA:
        raise SystemExit("Original delta-app hash mismatch")
    with SOURCE.open("rb") as f:
        f.seek(OFFSET)
        code = f.read(SIZE)
    asm_path = OUT / "text-offset-asm-01/10618cb04.assembly.json"
    instructions = json.loads(asm_path.read_text())["instructions"]
    if len(instructions) != SIZE // 4 or b"".join(bytes.fromhex(i["bytes"]) for i in instructions) != code:
        raise SystemExit("Original code differs from independently disassembled bytes")
    for i in instructions:
        mnemonic = i["mnemonic"]
        if mnemonic in ("bl", "blr", "br", "adr", "adrp"):
            raise SystemExit("External branch or PC-relative instruction")
        if mnemonic.startswith("b.") or mnemonic in ("b", "cbz", "cbnz", "tbz", "tbnz"):
            target = int(i["operands"].split(",")[-1].strip(), 16)
            if not (ADDRESS <= target < ADDRESS + SIZE):
                raise SystemExit("Branch exits function span")
    harness = ROOT / "tools/native_oracle_text.c"
    binary = OUT / "native_oracle_text"
    subprocess.run(["clang", "-O2", "-Wall", "-Wextra", "-arch", "arm64",
                    str(harness), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary), str(SOURCE)], text=True, capture_output=True)
    rows = []
    for line in result.stdout.splitlines():
        name, length, requested, actual, expected, raw = line.split("\t")
        rows.append({"scenario": name, "length": int(length), "requested": int(requested),
                     "actual": int(actual), "expected": int(expected), "input_hex": raw})
    receipt = {"original_binary": str(SOURCE.relative_to(ROOT)),
               "original_sha256": original_hash, "function": "deltadb::text::normalized_offset",
               "address": hex(ADDRESS), "file_offset": OFFSET, "code_size": SIZE,
               "code_sha256": hashlib.sha256(code).hexdigest(),
               "assembly": str(asm_path.relative_to(ROOT)),
               "harness_sha256": hash_file(harness), "harness_binary_sha256": hash_file(binary),
               "exit_code": result.returncode, "cases": rows, "stderr": result.stderr}
    (OUT / "text-offset-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("Original normalized_offset:", len(rows), "cases; exit", result.returncode)
    if result.stderr:
        sys.stderr.write(result.stderr)
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

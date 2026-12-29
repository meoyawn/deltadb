#!/usr/bin/env python3
"""Read-only Mach-O recovery inventory. This tool is not Delta source.

Preserves linker debug-map function lengths, demangled names, original locations,
and source-path strings. It does not manufacture Rust signatures or bodies.
"""
import collections
import gzip
import hashlib
import json
import mmap
import pathlib
import re
import struct
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEMANGLE = ROOT / "target/release/delta-symbol-demangle"
PATH_PATTERN = re.compile(rb"crates/[A-Za-z_0-9./-]+\.(?:rs|c|h)\b")


def dump(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


def inspect(relative):
    source = ROOT / relative
    output = ROOT / "analysis/inventory" / source.name
    output.mkdir(parents=True, exist_ok=True)
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    with source.open("rb") as stream:
        data = mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ)
        assert data[:4] == bytes.fromhex("cffaedfe"), "requires thin little-endian Mach-O64"
        commands = struct.unpack_from("<I", data, 16)[0]
        offset, sections, symtab = 32, [], None
        for _ in range(commands):
            command, length = struct.unpack_from("<II", data, offset)
            assert length >= 8 and offset + length <= len(data)
            if command == 0x19:
                count = struct.unpack_from("<I", data, offset + 64)[0]
                for i in range(count):
                    p = offset + 72 + i * 80
                    name, segment, address, size, file_offset = struct.unpack_from("<16s16sQQI", data, p)
                    flags = struct.unpack_from("<I", data, p + 64)[0]
                    sections.append({"index": len(sections) + 1,
                                     "name": name.split(b"\0")[0].decode(),
                                     "segment": segment.split(b"\0")[0].decode(),
                                     "address": address, "bytes": size,
                                     "file_offset": file_offset, "flags": flags})
            elif command == 2:
                symtab = struct.unpack_from("<IIII", data, offset + 8)
            offset += length
        assert symtab is not None
        symbols_offset, symbol_count, strings_offset, strings_bytes = symtab
        assert symbols_offset + symbol_count * 16 <= len(data)
        assert strings_offset + strings_bytes <= len(data)

        def name_at(index):
            assert index < strings_bytes
            end = data.find(b"\0", strings_offset + index, strings_offset + strings_bytes)
            assert end != -1
            return data[strings_offset + index:end].decode("utf-8", "replace")

        functions, debug_names, text_symbols = [], set(), []
        compilation_unit, object_path, pending = [], None, None
        types = collections.Counter()
        for i in range(symbol_count):
            index, kind, section_index, description, address = struct.unpack_from(
                "<IBBHQ", data, symbols_offset + i * 16)
            types[f"0x{kind:02x}"] += 1
            if kind in (0x64, 0x66, 0x24):
                name = name_at(index)
                if kind == 0x64:
                    if not name:
                        compilation_unit = []
                    else:
                        compilation_unit.append(name)
                elif kind == 0x66:
                    object_path = name
                elif name:
                    pending = {"address": f"0x{address:x}", "symbol": name,
                               "compilation_unit": list(compilation_unit),
                               "object_path": object_path,
                               "symbol_table_file_offset": symbols_offset + i * 16}
                elif pending is not None:
                    pending.update(bytes=address, size_evidence="N_FUN linker debug-map length")
                    functions.append(pending)
                    debug_names.add((int(pending["address"], 16), pending["symbol"]))
                    pending = None
            elif not kind & 0xe0 and kind & 0x0e == 0x0e and section_index:
                section = sections[section_index - 1]
                if (section["flags"] & 0x80000000
                        and section["address"] <= address < section["address"] + section["bytes"]):
                    text_symbols.append((address, name_at(index), section_index))

        for address, name, section_index in text_symbols:
            if (address, name) not in debug_names:
                functions.append({"address": f"0x{address:x}", "symbol": name,
                                  "bytes": None, "size_evidence": "unknown",
                                  "compilation_unit": [], "object_path": None,
                                  "symbol_table_file_offset": None})
        functions.sort(key=lambda row: (int(row["address"], 16), row["symbol"]))
        owner_counts, module_counts = collections.Counter(), collections.Counter()
        local_source_refs = collections.defaultdict(list)
        for section in sections:
            if section["flags"] & 0x80000000 or section["flags"] & 0xff in (1, 0xc, 0x12):
                continue
            start, end = section["file_offset"], section["file_offset"] + section["bytes"]
            if not start or end > len(data):
                continue
            for match in PATH_PATTERN.finditer(data, start, end):
                local_source_refs[match.group().decode()].append({
                    "file_offset": match.start(),
                    "address": f"0x{section['address'] + match.start() - start:x}",
                    "section": f"{section['segment']},{section['name']}"})

        with tempfile.TemporaryFile(mode="w+t") as names, tempfile.TemporaryFile(mode="w+t") as demangled:
            for row in functions:
                names.write(row["symbol"] + "\n")
            names.seek(0)
            subprocess.run([str(DEMANGLE)], stdin=names, stdout=demangled, check=True)
            demangled.seek(0)
            focused = output / "deltadb.functions.jsonl"
            with gzip.open(output / "functions.jsonl.gz", "wt") as all_out, focused.open("w") as core_out:
                written = 0
                for row, name in zip(functions, demangled):
                    row["demangled"] = name.rstrip("\n")
                    address = int(row["address"], 16)
                    section = next((s for s in sections if s["address"] <= address < s["address"] + s["bytes"]), None)
                    row["file_offset"] = section["file_offset"] + address - section["address"] if section else None
                    row["artifact_sha256"] = digest
                    owner = row["demangled"].lstrip("<&").split("::", 1)[0]
                    if re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", owner):
                        owner_counts[owner] += 1
                        if owner == "deltadb":
                            parts = row["demangled"].split("::")
                            module_counts[parts[1] if len(parts) > 1 else "<root>"] += 1
                    line = json.dumps(row, ensure_ascii=False, separators=(",", ":")) + "\n"
                    all_out.write(line)
                    written += 1
                    if "deltadb::" in row["demangled"]:
                        core_out.write(line)
            assert written == len(functions), "demangler returned fewer rows than the inventory"
            assert demangled.readline() == "", "demangler returned extra rows"
        paths = sorted(local_source_refs)
        (output / "source-paths.txt").write_text("\n".join(paths) + "\n")
        dump(output / "source-path-locations.json", local_source_refs)
        dump(output / "sections.json", sections)
        summary = {"artifact": relative, "sha256": digest, "bytes": len(data),
                   "symbol_table_entries": symbol_count, "symbol_types": dict(types),
                   "function_records": len(functions),
                   "unique_function_addresses": len(set(r["address"] for r in functions)),
                   "functions_with_linker_size": sum(r["bytes"] is not None for r in functions),
                   "source_path_strings": len(paths),
                   "definition_prefix_counts": dict(owner_counts.most_common()),
                   "deltadb_definition_module_counts": dict(module_counts.most_common()),
                   "limitations": [
                       "Demangled symbols describe surviving instantiations, not complete original Rust signatures or source.",
                       "N_SO/N_OSO are linker compilation-unit/object hints, not per-function source line mappings.",
                       "Source path strings establish a reference to a filename, not the contents of that file.",
                       "Prefix counts are a lexical classification; generic methods and trait implementations can mention several crates.",
                       "Only emitted symbols are inventoried; inlined or optimized-away functions may be absent."]}
        dump(output / "summary.json", summary)
        print(json.dumps({k: summary[k] for k in ("artifact", "function_records", "unique_function_addresses", "functions_with_linker_size", "source_path_strings")}))


if __name__ == "__main__":
    for binary in ("Delta.app/Contents/MacOS/delta-app", "Delta.app/Contents/MacOS/delta",
                   "Delta.app/Contents/Helpers/delta-pty-helper"):
        inspect(binary)

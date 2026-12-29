#!/usr/bin/env python3
"""Link handwritten recovered Rust to exact native bytes and retained evidence.

This verifies provenance, not semantic equivalence. A listed body can contain
decompiler errors; neither a matching symbol nor this map proves a translation.
"""
import collections
import bisect
import gzip
import hashlib
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[1]
TARGET = ROOT / "Delta.app/Contents/MacOS/delta-app"
EXPECTED = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"
ADDRESS = re.compile(r"0x1[0-9a-fA-F]{8}(?![0-9a-fA-F])")


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(4 * 1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def relative(path):
    return str(path.relative_to(ROOT))


def read_json(path):
    return json.loads((ROOT / path).read_text())


def main():
    if digest(TARGET) != EXPECTED:
        raise SystemExit("Original executable hash changed; refusing a misleading source map")
    refs = collections.defaultdict(list)
    sources = {}
    for source in sorted((ROOT / "recovered/deltadb-core").rglob("*.rs")):
        sources[relative(source)] = {"sha256": digest(source)}
        for line_number, line in enumerate(source.read_text().splitlines(), 1):
            for address in sorted(set(ADDRESS.findall(line))):
                refs[address.lower()].append({"path": relative(source), "line": line_number})

    entries = {a: {"address": a, "rust_references": r, "symbols": [], "function_addresses": [],
                   "native_byte_witnesses": [], "evidence": []} for a, r in sorted(refs.items())}
    ordered_addresses = sorted((int(a, 16), a) for a in entries)
    address_values = [a for a, _ in ordered_addresses]
    function_entries = collections.defaultdict(set)
    inventory = ROOT / "analysis/inventory/delta-app/functions.jsonl.gz"
    with gzip.open(inventory, "rt") as stream, TARGET.open("rb") as binary:
        for row_number, line in enumerate(stream, 1):
            row = json.loads(line)
            address = row["address"].lower()
            length, offset = row.get("bytes"), row.get("file_offset")
            start = int(address, 16)
            first = bisect.bisect_left(address_values, start)
            last = bisect.bisect_left(address_values, start + (length or 1))
            matching = ordered_addresses[first:last]
            body = None
            if matching and length and offset is not None:
                binary.seek(offset)
                body = binary.read(length)
                if len(body) != length:
                    raise SystemExit(f"Truncated function bytes: {address}")
            for annotated_value, annotated in matching:
                entry = entries[annotated]
                function_entries[address].add(annotated)
                entry["kind"] = "function-entry" if annotated == address else "instruction-in-function"
                if address not in entry["function_addresses"]:
                    entry["function_addresses"].append(address)
                entry["symbols"].append({"address": address, "demangled": row["demangled"], "symbol": row["symbol"],
                                          "inventory_line": row_number,
                                          "compilation_unit_hint": row.get("compilation_unit")})
                if body is None:
                    continue
                witness = {"function_address": address, "annotation_offset": annotated_value - start,
                           "file_offset": offset, "length": length,
                           "size_evidence": row.get("size_evidence"),
                           "sha256": hashlib.sha256(body).hexdigest()}
                if witness not in entry["native_byte_witnesses"]:
                    entry["native_byte_witnesses"].append(witness)

        sections = read_json("analysis/inventory/delta-app/sections.json")
        for address, entry in entries.items():
            if entry["native_byte_witnesses"]:
                continue
            value = int(address, 16)
            for section in sections:
                if (section["file_offset"] and not section["flags"] & 0x80000000
                        and section["address"] <= value < section["address"] + section["bytes"]):
                    offset = section["file_offset"] + value - section["address"]
                    length = min(64, section["address"] + section["bytes"] - value)
                    binary.seek(offset)
                    body = binary.read(length)
                    entry["kind"] = "data-address"
                    entry["native_byte_witnesses"].append({"file_offset": offset, "length": length,
                        "size_evidence": "64-byte address witness bounded by section; not a full string/schema length",
                        "sha256": hashlib.sha256(body).hexdigest(),
                        "section": section["segment"] + "," + section["name"]})
                    break

    def add(address, evidence):
        for annotated in function_entries.get(address.lower(), ()):
            entries[annotated]["evidence"].append({"function_address": address.lower(), **evidence})

    for kind in ("c", "rust"):
        manifest = f"analysis/decompiled/delta-app/{kind}-pseudocode/manifest.json"
        for row in read_json(manifest)["functions"]:
            if row.get("has_code") and row.get("path"):
                add(row["address"], {"kind": f"generated-{kind}-pseudocode", "path": row["path"],
                                     "code_sha256": row.get("code_sha256"),
                                     "unstructured_goto_placeholders": row.get("unstructured_goto_placeholders")})
    with (ROOT / "analysis/full-app/function_index.jsonl").open() as stream:
        for line in stream:
            row = json.loads(line)
            if row.get("has_code"):
                add(row["address"], {"kind": "generated-rust-pseudocode", "path": row["pseudocode_file"],
                                     "line": row["pseudocode_start_line"], "code_sha256": row.get("code_sha256"),
                                     "unstructured_goto_placeholders": row.get("unstructured_goto_panics"),
                                     "raw_json_path": row["raw_json_file"],
                                     "raw_json_byte_start": row["raw_json_byte_start"],
                                     "raw_json_byte_end": row["raw_json_byte_end"]})
    for row in read_json("analysis/large-functions/combined-manifest.json")["functions"]:
        if row.get("best_file"):
            add(row["address"], {"kind": "generated-rust-pseudocode", "path": row["best_file"],
                                 "code_sha256": row.get("best_body_sha256"),
                                 "unstructured_goto_placeholders": row.get("best_panic_placeholders")})
    for path in sorted((ROOT / "analysis/design").rglob("*")):
        if not path.is_file():
            continue
        match = re.fullmatch(r"(1[0-9a-fA-F]{8})\.(c|rs|assembly\.json)", path.name)
        if match:
            address = "0x" + match[1].lower()
            if address in function_entries:
                add(address, {"kind": "native-assembly" if match[2] == "assembly.json"
                              else f"generated-{match[2]}-pseudocode", "path": relative(path),
                              "file_sha256": digest(path)})

    files = {}
    for entry in entries.values():
        for evidence in entry["evidence"]:
            path = ROOT / evidence["path"]
            if path.exists() and evidence["path"] not in files:
                files[evidence["path"]] = {"sha256": digest(path), "bytes": path.stat().st_size}
    unresolved = [a for a, row in entries.items() if not row["native_byte_witnesses"]]
    without_pseudocode = [a for a, row in entries.items() if row.get("kind") != "data-address" and not row["evidence"]]
    result = {"schema_version": 2, "scope": "Address annotations in recovered core Rust, including literal metadata",
              "producer": {"path": relative(pathlib.Path(__file__).resolve()),
                           "sha256": digest(pathlib.Path(__file__).resolve())},
              "target": relative(TARGET), "target_sha256": EXPECTED,
              "warning": "Provenance verification does not establish algorithmic correctness or completeness.",
              "inventory": {"path": relative(inventory), "sha256": digest(inventory)},
              "rust_sources": sources, "evidence_files": dict(sorted(files.items())),
              "summary": {"annotated_addresses": len(entries), "unresolved_native_addresses": unresolved,
                          "without_indexed_pseudocode_or_assembly": without_pseudocode},
              "address_records": list(entries.values())}
    destination = ROOT / "design/source-map.json"
    temporary = destination.with_suffix(".json.tmp")
    temporary.write_text(json.dumps(result, indent=2) + "\n")
    temporary.replace(destination)
    print(json.dumps({"output": relative(destination), **result["summary"]}, indent=2))
    if unresolved:
        raise SystemExit(1)


if __name__ == "__main__":
    main()

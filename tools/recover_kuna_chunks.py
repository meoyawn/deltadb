#!/usr/bin/env python3
"""Recover complete Kuna v1.906 function records from interrupted job streams.

The layout is translated from Noelo-Lab/kuna v1.906, specifically
decompiler/crates/kuna-cli/src/jobs/wire.rs and
decompiler/crates/kuna-decomp/src/p5_types/kuna_structsynth/shard.rs.
This tool never executes or decompiles the target binary.
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import io
import json
import struct
import sys
from collections import Counter, defaultdict
from pathlib import Path


RESULT_MAGIC = b"KUNAJOBRES07"
SPEC_MAGIC = b"KUNAJOBSPEC3"
TARGET_SHA256 = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"
ROOT = Path(__file__).resolve().parents[1]
SNAPSHOTS = (
    ROOT / "analysis/full-app/aborted-all-job-snapshot",
    ROOT / "analysis/full-app/aborted-max4096-job-snapshot",
)
OUT = ROOT / "analysis/full-app/chunk-recovery"
INVENTORY = ROOT / "analysis/inventory/delta-app/functions.jsonl.gz"


class WireError(ValueError):
    pass


class Reader:
    def __init__(self, data: bytes):
        self.data = data
        self.pos = 0

    @property
    def remaining(self):
        return len(self.data) - self.pos

    def take(self, n):
        if n < 0 or n > self.remaining:
            raise WireError(f"truncated at {self.pos}: want {n}, have {self.remaining}")
        v = self.data[self.pos : self.pos + n]
        self.pos += n
        return v

    def unpack(self, fmt):
        size = struct.calcsize(fmt)
        return struct.unpack(fmt, self.take(size))[0]

    def u8(self):
        return self.unpack("<B")

    def u32(self):
        return self.unpack("<I")

    def u64(self):
        return self.unpack("<Q")

    def i32(self):
        return self.unpack("<i")

    def i64(self):
        return self.unpack("<q")

    def boolean(self):
        v = self.u8()
        if v not in (0, 1):
            raise WireError(f"invalid bool {v} at {self.pos - 1}")
        return bool(v)

    def string(self):
        n = self.u32()
        try:
            return self.take(n).decode("utf-8", errors="strict")
        except UnicodeDecodeError as exc:
            raise WireError(f"invalid UTF-8 at {self.pos - n}") from exc

    def opt_string(self):
        return self.string() if self.boolean() else None

    def count(self, min_bytes=1):
        n = self.u32()
        if n > self.remaining // min_bytes:
            raise WireError(f"impossible count {n} at {self.pos - 4}")
        return n

    def u64s(self):
        return [self.u64() for _ in range(self.count(8))]

    def object_location(self):
        if not self.boolean():
            return None
        return {"section_index": self.u64(), "section": self.string(), "offset": self.u64()}

    def end(self):
        if self.remaining:
            raise WireError(f"{self.remaining} unconsumed bytes at {self.pos}")


def read_recipe(r, depth=0):
    # Mirror v1.906's MAX_RECIPE_DEPTH from kuna_structsynth/shard.rs.
    if depth > 8:
        raise WireError("recipe depth exceeded")
    tag = r.u8()
    if tag == 0:
        return {"kind": "named", "name": r.string(), "id": r.u64(), "meta": r.i32(), "size": r.i32()}
    if tag == 1:
        return {"kind": "pointer", "size": r.i32(), "wordsize": r.u32(), "to": read_recipe(r, depth + 1)}
    if tag == 2:
        return {"kind": "array", "count": r.i32(), "elem": read_recipe(r, depth + 1)}
    raise WireError(f"invalid recipe tag {tag}")


def read_key(r):
    return {"offset": r.i32(), "width": r.i32(), "ty": r.string(), "pointer": r.boolean(), "opaque": r.boolean()}


def read_request(r):
    q = {"size": r.i32(), "want_size": r.i32()}
    q["want_fields"] = [read_key(r) for _ in range(r.count(10))]
    own = []
    for _ in range(r.count(9)):
        item = {"offset": r.i32(), "size": r.i32()}
        item["claim"] = read_key(r) if r.boolean() else None
        own.append(item)
    q["own"] = own
    q["unclaimed"] = [[r.i32(), r.i32()] for _ in range(r.count(8))]
    fields = []
    for _ in range(r.count(13)):
        item = {"ident": r.i32(), "offset": r.i32(), "name": r.string()}
        item["ty"] = read_recipe(r) if r.boolean() else None
        fields.append(item)
    q["fields"] = fields
    return q


def read_synth(r):
    if not r.boolean():
        return None
    record = {"off_script": r.boolean()}
    record["requests"] = [read_request(r) for _ in range(r.count(4))]
    answers = []
    for _ in range(r.count(1)):
        if not r.boolean():
            answers.append(None)
        else:
            name = r.string()
            answers.append({"name": name, "definition": read_request(r) if r.boolean() else None})
    record["answers"] = answers
    return record


def read_entry(r):
    return [r.string(), r.u64()]


def read_storage(r):
    return [read_entry(r), r.i64()]


def read_pointerargs(r):
    if not r.boolean():
        return None
    record = {"entry": read_entry(r)}
    params = []
    for _ in range(r.count(1)):
        params.append({"storage": read_storage(r), "spelling": r.string()} if r.boolean() else None)
    record["parameters"] = params
    calls = []
    for _ in range(r.count(44)):
        calls.append({
            "callee": read_entry(r), "index": r.u64(), "storage": read_storage(r),
            "actual": r.string(), "line": r.u64(), "column": r.u64(),
            "expression": r.string(),
        })
    record["calls"] = calls
    return record


def decode_result(body):
    r = Reader(body)
    result = {"address": r.u64(), "byte_address": r.u64(), "size": r.i64(), "name": r.string()}
    result["code"] = r.opt_string()
    result["error"] = r.opt_string()
    result["proto"] = r.opt_string()
    result["object_location"] = r.object_location()
    result["aliases"] = [r.string() for _ in range(r.count(4))]
    result["line_mappings"] = [
        {"line_number": r.u64(), "addresses": r.u64s()}
        for _ in range(r.count(12))
    ]
    variables = []
    for _ in range(r.count(35)):
        v = {"name": r.string(), "type_name": r.string(), "is_param": r.u8() != 0}
        v["arg_index"] = r.u64() if r.boolean() else None
        v["stack_offset"] = r.i64() if r.boolean() else None
        v["size"] = r.i64()
        v["line_numbers"] = [r.u64() for _ in range(r.count(8))]
        v["addresses"] = r.u64s()
        variables.append(v)
    result["variables"] = variables
    result["types"] = [
        {"name": r.string(), "definition": r.string(), "size": r.i64()}
        for _ in range(r.count(16))
    ]
    stack_objects = []
    for _ in range(r.count(25)):
        obj = {"id": r.string(), "name": r.string(), "stack_offset": r.i64(), "size": r.i64(), "defined": r.boolean()}
        obj["uses"] = [
            {"address": r.u64(), "slot": r.i32(), "type_name": r.string()}
            for _ in range(r.count(16))
        ]
        stack_objects.append(obj)
    result["stack_objects"] = stack_objects
    result["globals"] = [
        {"address": r.u64(), "name": r.string(), "declaration": r.string(), "size": r.i64(), "bits": r.u8()}
        for _ in range(r.count(25))
    ]
    field_calls = []
    for _ in range(r.count(9)):
        field_calls.append({"record": r.string(), "field": r.string(), "declaration": r.opt_string()})
    result["field_calls"] = field_calls
    result["callee_hints"] = r.u64s()
    result["synth"] = read_synth(r)
    result["pointerargs"] = read_pointerargs(r)
    r.end()
    return result


def decode_spec(data):
    r = Reader(data)
    if r.take(len(SPEC_MAGIC)) != SPEC_MAGIC:
        raise WireError("bad spec magic")
    targets = {}
    for _ in range(r.count(28)):
        addr = r.u64()
        space, name = r.string(), r.string()
        aliases = [r.string() for _ in range(r.count(4))]
        size = r.u64()
        location = r.object_location()
        provenance = r.u8()
        if provenance not in (0, 1, 2):
            raise WireError("bad spec provenance")
        binding = r.opt_string()
        synth = [r.opt_string() for _ in range(r.count(1))] if r.boolean() else None
        targets[addr] = {"space": space, "name": name, "aliases": aliases, "size": size,
                         "object_location": location, "provenance": provenance,
                         "binding": binding, "synth_answers": synth}
    r.end()
    return targets


def decode_stream(path, targets):
    data = path.read_bytes()
    report = {"path": str(path.relative_to(ROOT)), "size": len(data), "sha256": hashlib.sha256(data).hexdigest(),
              "complete_frames": 0, "code_frames": 0, "error_frames": 0, "no_code_or_error": 0,
              "tail_bytes": 0, "tail_reason": None, "spec_targets": len(targets)}
    results = []
    if not data:
        report["tail_reason"] = "empty file: no stream magic or frames"
        return results, report
    if not data.startswith(RESULT_MAGIC):
        report["tail_bytes"] = len(data)
        report["tail_reason"] = "missing stream magic"
        return results, report
    pos = len(RESULT_MAGIC)
    while pos < len(data):
        start = pos
        if len(data) - pos < 5:
            report["tail_reason"] = "incomplete frame envelope"
            break
        kind = data[pos]
        body_len = struct.unpack_from("<I", data, pos + 1)[0]
        pos += 5
        if kind != 1:
            report["tail_reason"] = f"unsupported frame kind {kind}"
            pos = start
            break
        if body_len > len(data) - pos:
            report["tail_reason"] = f"incomplete body: declared {body_len} bytes, available {len(data) - pos}"
            pos = start
            break
        body = data[pos : pos + body_len]
        try:
            record = decode_result(body)
        except WireError as exc:
            report["tail_reason"] = f"malformed complete frame at {start}: {exc}"
            pos = start
            break
        if record["address"] not in targets:
            report["tail_reason"] = f"frame at {start} address 0x{record['address']:x} absent from matching chunk spec"
            pos = start
            break
        record["stream"] = report["path"]
        record["frame_offset"] = start
        record["frame_length"] = body_len + 5
        record["frame_sha256"] = hashlib.sha256(data[start : pos + body_len]).hexdigest()
        record["address_hex"] = f"0x{record['address']:x}"
        record["target_spec_name"] = targets[record["address"]]["name"]
        results.append(record)
        report["complete_frames"] += 1
        report["code_frames" if record["code"] is not None else "error_frames" if record["error"] is not None else "no_code_or_error"] += 1
        pos += body_len
    report["tail_bytes"] = len(data) - pos
    return results, report


def load_symbols(addresses):
    found = defaultdict(list)
    with gzip.open(INVENTORY, "rt", encoding="utf-8") as fh:
        for line in fh:
            item = json.loads(line)
            addr = int(item["address"], 16)
            if addr in addresses:
                found[addr].append({k: item.get(k) for k in (
                    "symbol", "demangled", "bytes", "file_offset", "compilation_unit", "size_evidence")})
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--summary-only", action="store_true", help="validate and count, without writing extracted records")
    parser.add_argument("--extract", metavar="ADDRESS", help="print exact recovered Rust pseudocode for one address")
    args = parser.parse_args()
    if args.extract:
        wanted = int(args.extract, 0)
        matches = []
        with gzip.open(OUT / "records.jsonl.gz", "rt", encoding="utf-8") as fh:
            for line in fh:
                record = json.loads(line)
                if record["address"] == wanted and record["code"] is not None:
                    matches.append(record)
        if not matches:
            raise SystemExit(f"no recovered code for 0x{wanted:x}")
        if len(matches) != 1:
            raise SystemExit(f"0x{wanted:x} has {len(matches)} code records; inspect records.jsonl.gz to choose provenance")
        sys.stdout.write(matches[0]["code"])
        return
    records, streams = [], []
    for snapshot in SNAPSHOTS:
        for path in sorted(snapshot.glob("chunk*.res")):
            spec = path.with_suffix(".spec")
            if not spec.exists():
                raise SystemExit(f"missing matching spec: {spec}")
            targets = decode_spec(spec.read_bytes())
            found, report = decode_stream(path, targets)
            streams.append(report)
            records.extend(found)
    symbols = load_symbols({r["address"] for r in records})
    for record in records:
        inventory = symbols.get(record["address"], [])
        record["symbol_inventory"] = inventory
        record["demangled"] = inventory[0]["demangled"] if inventory else None
        record["binary_sha256"] = TARGET_SHA256
    by_addr = Counter(r["address_hex"] for r in records)
    code_by_addr = Counter(r["address_hex"] for r in records if r["code"] is not None)
    manifest = {
        "format": "KUNAJOBRES07", "producer_tag": "v1.906",
        "producer_source": [
            "https://github.com/Noelo-Lab/kuna/blob/v1.906/decompiler/crates/kuna-cli/src/jobs/wire.rs",
            "https://github.com/Noelo-Lab/kuna/blob/v1.906/decompiler/crates/kuna-decomp/src/p5_types/kuna_structsynth/shard.rs",
        ],
        "target_binary_sha256": TARGET_SHA256,
        "streams": streams,
        "total_complete_records": len(records),
        "total_code_records": sum(r["code"] is not None for r in records),
        "total_error_records": sum(r["error"] is not None for r in records),
        "unique_record_addresses": len(by_addr),
        "unique_code_addresses": len(code_by_addr),
        "duplicate_addresses": {addr: n for addr, n in sorted(by_addr.items()) if n > 1},
        "duplicate_code_addresses": {addr: n for addr, n in sorted(code_by_addr.items()) if n > 1},
        "addresses_missing_symbol_inventory": sorted({r["address_hex"] for r in records if not r["symbol_inventory"]}),
    }
    if not args.summary_only:
        OUT.mkdir(parents=True, exist_ok=True)
        with (OUT / "records.jsonl.gz").open("wb") as raw:
            with gzip.GzipFile(filename="", fileobj=raw, mode="wb", compresslevel=6, mtime=0) as zipped:
                with io.TextIOWrapper(zipped, encoding="utf-8") as fh:
                    for record in records:
                        fh.write(json.dumps(record, ensure_ascii=False, separators=(",", ":")) + "\n")
        with (OUT / "index.jsonl").open("w", encoding="utf-8") as fh:
            for record in records:
                code = record["code"]
                entry = {k: record[k] for k in (
                    "address_hex", "name", "demangled", "size", "stream", "frame_offset", "frame_length",
                    "frame_sha256", "error", "proto",
                )}
                entry["code_bytes"] = len(code.encode("utf-8")) if code is not None else None
                entry["code_sha256"] = hashlib.sha256(code.encode("utf-8")).hexdigest() if code is not None else None
                fh.write(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
        code_dir = OUT / "pseudocode"
        code_dir.mkdir(exist_ok=True)
        groups = defaultdict(list)
        for record in records:
            if record["code"] is not None:
                groups[record["stream"]].append(record)
        for stream, group in sorted(groups.items()):
            source = Path(stream)
            output = code_dir / f"{source.parent.name}-{source.stem}.rs"
            with output.open("w", encoding="utf-8", newline="\n") as fh:
                fh.write("// Kuna v1.906 recovered Rust pseudocode. This is not original or guaranteed compilable Rust.\n")
                fh.write(f"// Target Mach-O SHA-256: {TARGET_SHA256}\n")
                fh.write(f"// Saved worker stream: {stream}\n\n")
                for record in group:
                    code = record["code"]
                    fh.write(f"// BEGIN {record['address_hex']} frame_offset={record['frame_offset']} ")
                    fh.write(f"frame_length={record['frame_length']} frame_sha256={record['frame_sha256']}\n")
                    fh.write(f"// demangled: {json.dumps(record['demangled'], ensure_ascii=False)}\n")
                    fh.write(code)
                    if not code.endswith("\n"):
                        fh.write("\n")
                    fh.write(f"// END {record['address_hex']}\n\n")
        (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps({k: v for k, v in manifest.items() if k not in ("duplicate_addresses", "duplicate_code_addresses")}, indent=2))
    print(f"duplicate addresses: {len(manifest['duplicate_addresses'])}; duplicate code addresses: {len(manifest['duplicate_code_addresses'])}")


if __name__ == "__main__":
    main()

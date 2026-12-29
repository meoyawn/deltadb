#!/usr/bin/env python3
"""Preserve exact checkpoint SQL byte ranges cited by the recovered state code."""

import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BINARY = ROOT / "Delta.app/Contents/MacOS/delta-app"
SECTIONS = ROOT / "analysis/inventory/delta-app/sections.json"
OUT = Path(__file__).resolve().parent / "sql"
EXPECTED_SHA256 = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"

# virtual address and byte length are immediate operands in the named C functions.
QUERIES = {
    "insert_publication": (0x1091e22a8, 0x20e, 0x105e8e308),
    "oldest_publication_in_phase": (0x1091f9c2e, 0x475, 0x105ea9cdc),
    "transition_publication_phase": (0x1091fa0a3, 0xb2, 0x105eaa858),
    "next_timeline_evolution": (0x1091f8224, 0x1b4, 0x105e96d54),
    "attach_timeline_evolution": (0x1091e321d, 0x1a4, 0x105e9e548),
    "finish_timeline_evolution": (0x1091e33c1, 0xbb, 0x105e9f09c),
    "record_timeline_target": (0x1091e36d6, 0x158, 0x105eac378),
    "proof_covers_delta": (0x1091fa155, 0x1e3, 0x105eaacd4),
    "prune_archive_presence": (0x1091f963f, 0x96, 0x105ea6970),
    "prune_delta_value_count": (0x1091f96d5, 0xcc, 0x105ea6970),
    "prune_overflow_chunks": (0x1091f97fb, 0xa8, 0x105ea6970),
    "prune_delta_values": (0x1091f98a3, 0x99, 0x105ea6970),
    "next_builder_work": (0x1091fb240, 0x10b, 0x105eb09e4),
    "finish_builder_delete_work": (0x1091e3dae, 0x10d, 0x105eb3e88),
    "finish_builder_settle_state": (0x1091e3ebb, 0x11f, 0x105eb3e88),
    "record_builder_state": (0x1091e3a0c, 0x1d4, 0x105eb3644),
    "record_builder_work": (0x1091e3be0, 0x1ce, 0x105eb3644),
    "finish_builder_work_delete": (0x1091fb34b, 0xf9, 0x105eb1574),
    "finish_builder_work_requeue": (0x1091fb444, 0x1aa, 0x105eb1574),
    "next_archived_pack_to_prune": (0x1091fa8c8, 0x328, 0x105eae194),
    "prune_pack_cursor_cas": (0x1091fadf3, 0x111, 0x105eae194),
    "prune_pack_segment_delete": (0x1091faf2b, 0x180, 0x105eae194),
    "prune_pack_segment_update": (0x1091fb0ab, 0xdb, 0x105eae194),
    "prune_pack_metadata_delete": (0x1091fb186, 0x90, 0x105eae194),
}


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    image = BINARY.read_bytes()
    assert sha256(image) == EXPECTED_SHA256
    sections = json.loads(SECTIONS.read_text())
    OUT.mkdir(exist_ok=True)
    records = []
    for name, (address, length, caller) in QUERIES.items():
        section = next(s for s in sections
                       if s["file_offset"] and s["address"] <= address
                       and address + length <= s["address"] + s["bytes"])
        offset = section["file_offset"] + address - section["address"]
        raw = image[offset:offset + length]
        raw.decode("utf-8")
        path = OUT / (name + ".sql")
        if path.exists():
            assert path.read_bytes() == raw, f"existing SQL changed: {path}"
        else:
            path.write_bytes(raw)
        records.append({"name": name, "virtual_address": hex(address),
                        "file_offset": hex(offset), "byte_length": length,
                        "sha256": sha256(raw), "caller_address": hex(caller),
                        "file": str(path.relative_to(ROOT)),
                        "binary_sha256": EXPECTED_SHA256})
    manifest = OUT / "manifest.json"
    serialized = json.dumps(records, indent=2) + "\n"
    if manifest.exists():
        previous = json.loads(manifest.read_text())
        assert previous == records[:len(previous)], "existing SQL provenance changed"
    manifest.write_text(serialized)
    print(f"Preserved {len(records)} exact SQL statements")


if __name__ == "__main__":
    main()

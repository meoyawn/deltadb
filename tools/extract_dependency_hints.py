#!/usr/bin/env python3
"""Recover exact Cargo-registry directory references, not a Cargo.lock file."""
import collections
import hashlib
import json
import mmap
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[1]
PATTERN = re.compile(
    rb"registry/src/([^/\x00\s]+)/([A-Za-z0-9_-]+)-(\d+\.\d+\.\d+(?:[-+][A-Za-z0-9_.-]+)?)/")
OUTPUT = ROOT / "analysis/dependency-hints"
OUTPUT.mkdir(exist_ok=True)
summaries = []
for binary in ("delta-app", "delta"):
    inventory = ROOT / "analysis/inventory" / binary
    identity = json.loads((inventory / "summary.json").read_text())
    sections = json.loads((inventory / "sections.json").read_text())
    path = ROOT / identity["artifact"]
    packages = collections.defaultdict(list)
    with path.open("rb") as stream:
        data = mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ)
        assert hashlib.sha256(data).hexdigest() == identity["sha256"]
        for section in sections:
            if section["segment"] not in {"__TEXT", "__DATA_CONST"} or section["flags"] & 0x80000000:
                continue
            start, end = section["file_offset"], section["file_offset"] + section["bytes"]
            if not start or end > len(data):
                continue
            for match in PATTERN.finditer(data, start, end):
                registry, name, version = (part.decode("ascii") for part in match.groups())
                raw = match.group()
                packages[name, version].append({
                    "registry_directory": registry,
                    "observed_directory_reference": raw.decode("ascii"),
                    "file_offset": match.start(), "bytes": len(raw),
                    "address": hex(section["address"] + match.start() - start),
                    "section": section["segment"] + "," + section["name"],
                    "reference_sha256": hashlib.sha256(raw).hexdigest()})
        data.close()
    result = {"artifact": identity["artifact"], "artifact_sha256": identity["sha256"],
              "evidence_kind": "Observed embedded registry-directory strings; dependency membership/version is inferred",
              "package_version_pairs": len(packages),
              "occurrences": sum(map(len, packages.values())),
              "packages": [{"name_hint": name, "version_hint": version, "locations": locations}
                           for (name, version), locations in sorted(packages.items())],
              "limitations": [
                  "Path strings do not authenticate dependency identity, source, or version.",
                  "Only embedded registry-directory references are inventoried; absent references do not mean absent dependencies.",
                  "This is not cargo-auditable metadata, a complete dependency graph, or a recovered Cargo.lock."]}
    (OUTPUT / (binary + ".json")).write_text(json.dumps(result, indent=2) + "\n")
    summaries.append({key: result[key] for key in ("artifact", "package_version_pairs", "occurrences")})
print(json.dumps(summaries, indent=2))

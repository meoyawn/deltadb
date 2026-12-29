#!/usr/bin/env python3
"""Export an explicit Kuna Rust-pseudocode cohort and index its raw JSON.

The output is decompiler pseudocode, not Delta's original Rust source. The
default cohort is the first-party selection described in the output manifest.
Use --cohort code-small to attempt every discovered code-backed function of
at most 4096 bytes; this can take hours. Existing raw JSON can be indexed with
--process-only without invoking Kuna again.
"""

import argparse
import collections
import gzip
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import time
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parents[1]
TARGET = ROOT / "Delta.app/Contents/MacOS/delta-app"
KUNA = ROOT / "tools/kuna-v1.906/kuna"
INVENTORY = ROOT / "analysis/inventory/delta-app/functions.jsonl.gz"
KUNA_INVENTORY = ROOT / "analysis/decompiled/delta-app/kuna-function-inventory.json"
OUTPUT = ROOT / "analysis/full-app"
EXPECTED_SHA256 = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"
FIRST_PARTY = {
    "deltadb", "delta_app", "delta_common", "delta_runner", "delta_headless",
    "delta_ipc", "delta_settings", "thread", "worktree_mount", "tools",
    "thread_view", "acp_client", "language_models_cloud", "delta_model_providers",
    "local_turns", "agent", "agent_profiles", "agent_skills",
}
FIRST_PARTY_RE = re.compile(r"(?:^|[< ])(" + "|".join(sorted(FIRST_PARTY)) + r")::")
FIRST_SEGMENT_RE = re.compile(r"(?:^|<| as )([A-Za-z_][A-Za-z_0-9]*)::")
MAX_PART_BYTES = 8 * 1024 * 1024


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(4 * 1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def inventory_rows():
    with gzip.open(INVENTORY, "rt") as stream:
        for line in stream:
            yield json.loads(line)


def first_party_addresses(max_size):
    """Match the recorded first-party selector, including its exclusions."""
    seen_names, seen_addresses, selected = set(), set(), []
    for row in inventory_rows():
        name, size = row["demangled"], row["bytes"]
        parts = name.lstrip("<").split("::")
        if (parts[0] not in FIRST_PARTY or "{closure" in name or " as " in name
                or not size or size > max_size or name in seen_names
                or row["address"] in seen_addresses):
            continue
        seen_names.add(name)
        seen_addresses.add(row["address"])
        selected.append(row)
    return selected


def command_for(cohort, max_size, jobs, seconds):
    command = [str(KUNA), "decompile-all", str(TARGET)]
    selection = []
    if cohort == "first-party":
        selection = first_party_addresses(max_size)
        for row in selection:
            command += ["--addr", row["address"]]
    else:
        command += ["--max-size", str(max_size)]
    command += ["--language", "rust", "--json", "--jobs", str(jobs),
                "--max-fn-seconds", str(seconds), "--option", "structsynth", "off"]
    return command, selection


def command_for_batch(selection, jobs, seconds):
    command = [str(KUNA), "decompile-all", str(TARGET)]
    for row in selection:
        command += ["--addr", row["address"]]
    command += ["--language", "rust", "--json", "--jobs", str(jobs),
                "--max-fn-seconds", str(seconds), "--option", "structsynth", "off"]
    return command


def parse_raw(path):
    """Yield one function at a time from Kuna's pretty-printed JSON output.

    This intentionally relies on Kuna's 1.906 four-space object indentation;
    each object is parsed with json.loads, so escaped code cannot masquerade
    as a record boundary. The original full JSON remains untouched.
    """
    header = {}
    with path.open("rb") as stream:
        line_number = 0
        while True:
            line = stream.readline()
            line_number += 1
            if not line:
                raise ValueError("No functions array; raw JSON incomplete")
            if line.startswith(b'  "functions": ['):
                break
            if line.startswith(b'  "') and b": " in line:
                key, value = line.strip().rstrip(b",").split(b": ", 1)
                header[json.loads(key)] = json.loads(value)
        yield "header", header
        while True:
            start_byte = stream.tell()
            start_line = line_number + 1
            line = stream.readline()
            line_number += 1
            if not line:
                raise ValueError("Unterminated functions array; raw JSON incomplete")
            if line.startswith(b"  ]"):
                break
            if line == b"\n":
                continue
            if not line.startswith(b"    {"):
                raise ValueError(f"Unexpected function start at raw line {line_number}")
            parts = [line]
            while not line.startswith(b"    }"):
                line = stream.readline()
                line_number += 1
                if not line:
                    raise ValueError(f"Truncated function starting at raw line {start_line}")
                parts.append(line)
            record = json.loads(b"".join(parts).rstrip().rstrip(b","))
            yield "function", (record, start_byte, stream.tell(), start_line, line_number)
        tail = stream.read()
        # The original is preserved even if the suffix contains new fields.
        yield "tail", {"closed_json_object": tail.rstrip().endswith(b"}"),
                       "tail_bytes": len(tail)}


def group_name(demangled):
    found = FIRST_PARTY_RE.search(demangled)
    if found:
        return found.group(1)
    found = FIRST_SEGMENT_RE.search(demangled)
    return found.group(1) if found else "unknown"


class GroupFiles:
    def __init__(self, directory):
        self.directory = directory
        self.state = {}
        self.open_files = collections.OrderedDict()

    def append(self, group, address, name, demangled, error, code):
        info = self.state.setdefault(group, {"part": 0, "bytes": 0, "lines": 0,
                                             "functions": 0, "parts": []})
        prefix = ("// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.\n"
                  f"// Address: {address:#x}; symbol: {name}\n"
                  f"// Demangled: {demangled}\n")
        if error is not None:
            prefix += "// Kuna error: " + json.dumps(error, ensure_ascii=False) + "\n"
        body = prefix + (code or "// No code emitted by Kuna.\n")
        if not body.endswith("\n"):
            body += "\n"
        body += "\n"
        data = body.encode("utf-8")
        if info["bytes"] and info["bytes"] + len(data) > MAX_PART_BYTES:
            info["part"] += 1
            info["bytes"] = 0
            info["lines"] = 0
        path = self.directory / group / f"part-{info['part']:04d}.rs"
        if str(path) not in self.open_files:
            if len(self.open_files) >= 32:
                _, old = self.open_files.popitem(last=False)
                old.close()
            path.parent.mkdir(parents=True, exist_ok=True)
            handle = path.open("a", encoding="utf-8")
            self.open_files[str(path)] = handle
        else:
            handle = self.open_files[str(path)]
            self.open_files.move_to_end(str(path))
        start_line = info["lines"] + 1
        handle.write(body)
        info["bytes"] += len(data)
        info["lines"] += body.count("\n")
        info["functions"] += 1
        relative = str(path.relative_to(ROOT))
        if relative not in info["parts"]:
            info["parts"].append(relative)
        return relative, start_line

    def close(self):
        for handle in self.open_files.values():
            handle.close()


def process_raw(raws, output, cohort, selection, max_size, batch_statuses=None,
                retry_raws=None, retry_statuses=None):
    output.mkdir(parents=True, exist_ok=True)
    pseudocode = output / "rust-pseudocode"
    if pseudocode.exists():
        shutil.rmtree(pseudocode)
    pseudocode.mkdir(exist_ok=True)
    group_files = GroupFiles(pseudocode)
    metadata_by_address = {}
    for row in inventory_rows():
        address = int(row["address"], 16)
        metadata_by_address.setdefault(address, row)
    selected_addresses = {int(row["address"], 16) for row in selection}
    counts = collections.Counter()
    emitted_addresses = set()
    raw_documents = []
    retry_documents = []
    retry_items = {}
    for retry_raw in retry_raws or []:
        retry_document = {"path": str(retry_raw.relative_to(ROOT)),
                          "bytes": retry_raw.stat().st_size,
                          "sha256": sha256(retry_raw),
                          "header": {}, "tail": {}, "parsed_functions": 0}
        for kind, value in parse_raw(retry_raw):
            if kind == "header":
                retry_document["header"] = value
            elif kind == "tail":
                retry_document["tail"] = value
            else:
                item, byte_start, byte_end, line_start, line_end = value
                retry_document["parsed_functions"] += 1
                if item.get("error") is None and item.get("code"):
                    retry_items[item["address"]] = (retry_document["path"], value)
        if (retry_document["header"].get("count") != retry_document["parsed_functions"]
                or not retry_document["tail"].get("closed_json_object")):
            raise ValueError("Retry raw JSON failed integrity checks")
        retry_documents.append(retry_document)
    index_path = output / "function_index.jsonl"
    error_path = output / "function_errors.jsonl"
    initial_error_path = output / "initial_function_errors.jsonl"
    try:
        with (index_path.open("w") as index, error_path.open("w") as errors,
              initial_error_path.open("w") as initial_errors):
            for raw in raws:
                document = {"path": str(raw.relative_to(ROOT)),
                            "bytes": raw.stat().st_size, "sha256": sha256(raw),
                            "header": {}, "tail": {}, "parsed_functions": 0}
                for kind, value in parse_raw(raw):
                    if kind == "header":
                        document["header"] = value
                        continue
                    if kind == "tail":
                        document["tail"] = value
                        continue
                    item, byte_start, byte_end, line_start, line_end = value
                    address = item["address"]
                    if address in emitted_addresses:
                        raise ValueError(f"Duplicate emitted address {address:#x} across raw batches")
                    emitted_addresses.add(address)
                    initial_error = item.get("error")
                    source_document = document["path"]
                    source_byte_start, source_byte_end = byte_start, byte_end
                    source_line_start, source_line_end = line_start, line_end
                    recovered_by_retry = False
                    if initial_error is not None and address in retry_items:
                        source_document, retry_value = retry_items[address]
                        (item, source_byte_start, source_byte_end,
                         source_line_start, source_line_end) = retry_value
                        recovered_by_retry = True
                    row = metadata_by_address.get(address, {})
                    demangled = row.get("demangled") or item["name"]
                    group = group_name(demangled)
                    error = item.get("error")
                    code = item.get("code") or ""
                    path, pseudocode_line = group_files.append(
                        group, address, item["name"], demangled, error, code)
                    index_row = {
                        "address": hex(address), "symbol": item["name"],
                        "demangled": demangled, "group": group,
                        "function_size_bytes": item.get("size"),
                        "pseudocode_file": path, "pseudocode_start_line": pseudocode_line,
                        "raw_json_file": source_document,
                        "raw_json_byte_start": source_byte_start,
                        "raw_json_byte_end": source_byte_end,
                        "raw_json_line_start": source_line_start,
                        "raw_json_line_end": source_line_end,
                        "baseline_raw_json_file": document["path"],
                        "baseline_raw_json_byte_start": byte_start,
                        "baseline_raw_json_byte_end": byte_end,
                        "initial_error": initial_error,
                        "recovered_by_retry": recovered_by_retry,
                        "error": error, "has_code": bool(code),
                        "unstructured_gotos_reported": item.get("unstructured_gotos"),
                        "unstructured_goto_panics": code.count('panic!("kuna: unstructured goto'),
                        "code_sha256": hashlib.sha256(code.encode()).hexdigest(),
                    }
                    index.write(json.dumps(index_row, ensure_ascii=False) + "\n")
                    counts["returned"] += 1
                    if cohort == "first-party" and address not in selected_addresses:
                        counts["returned_outside_selection"] += 1
                    counts["initial_errors"] += initial_error is not None
                    counts["recovered_by_retry"] += recovered_by_retry
                    counts["with_code"] += bool(code)
                    counts["errors"] += error is not None
                    counts["no_code"] += not bool(code)
                    counts["unstructured_goto_panics"] += index_row["unstructured_goto_panics"]
                    document["parsed_functions"] += 1
                    if error is not None:
                        errors.write(json.dumps(index_row, ensure_ascii=False) + "\n")
                    if initial_error is not None:
                        initial_errors.write(json.dumps(index_row, ensure_ascii=False) + "\n")
                raw_documents.append(document)
    finally:
        group_files.close()
    # Kuna's own inventory includes 1,577 zero-size discoveries that its
    # CODE-backed decompile-all deliberately omits. Retain every omission.
    omissions = output / "omissions.jsonl"
    omission_reasons = collections.Counter()
    omitted_addresses = set()
    with KUNA_INVENTORY.open() as stream, omissions.open("w") as omitted:
        inventory = json.load(stream)
        for entry in inventory["functions"]:
            address = entry["address"]
            if address in emitted_addresses:
                continue
            omitted_addresses.add(address)
            size = entry.get("size") or 0
            if not size:
                reason = "zero_size_or_not_code_backed"
            elif size > max_size:
                reason = "above_size_limit"
            elif cohort == "first-party" and address not in selected_addresses:
                reason = "outside_first_party_selection"
            else:
                reason = "requested_but_not_returned"
            omission_reasons[reason] += 1
            omitted.write(json.dumps({"address": entry["address_hex"],
                                      "name": entry["name"], "size": size,
                                      "reason": reason}, ensure_ascii=False) + "\n")
        for row in selection:
            address = int(row["address"], 16)
            if address in emitted_addresses or address in omitted_addresses:
                continue
            reason = "selected_address_absent_from_kuna_inventory"
            omission_reasons[reason] += 1
            omitted.write(json.dumps({"address": row["address"],
                                      "name": row["symbol"], "size": row["bytes"],
                                      "reason": reason}, ensure_ascii=False) + "\n")
    count_matches_header = all(d["header"].get("count") == d["parsed_functions"]
                               for d in raw_documents)
    closed_json_object = all(bool(d["tail"].get("closed_json_object"))
                             for d in raw_documents)
    recorded_batches_complete = (
        cohort != "first-party" or
        (sum(status.get("address_count", 0) for status in (batch_statuses or []))
         == len(selection) and all(status.get("exit_code") == 0
                                   for status in (batch_statuses or []))))
    manifest = {
        "description": "Unverified Kuna Rust-language pseudocode, not original Rust source",
        "input_binary": str(TARGET), "input_sha256": sha256(TARGET),
        "expected_input_sha256": EXPECTED_SHA256,
        "kuna_binary": str(KUNA), "kuna_sha256": sha256(KUNA),
        "inventory": str(KUNA_INVENTORY.relative_to(ROOT)),
        "inventory_sha256": sha256(KUNA_INVENTORY),
        "symbol_inventory": str(INVENTORY.relative_to(ROOT)),
        "symbol_inventory_sha256": sha256(INVENTORY),
        "raw_documents": raw_documents, "retry_documents": retry_documents,
        "retry_attempts": retry_statuses or [],
        "cohort": cohort,
        "selected_address_count": len(selection),
        "batch_statuses": batch_statuses or [],
        "counts": dict(counts), "omission_reasons": dict(omission_reasons),
        "integrity": {"count_matches_header": count_matches_header,
                      "closed_json_object": closed_json_object,
                      "all_recorded_batches_complete": recorded_batches_complete,
                      "returned_matches_selected_count": counts["returned"] == len(selection)
                      if cohort == "first-party" else None,
                      "no_returned_addresses_outside_selection":
                      counts["returned_outside_selection"] == 0
                      if cohort == "first-party" else None},
        "pseudocode_groups": group_files.state,
        "limitations": [
            "Native decompilation cannot recover the original Rust source, types, ownership, macros, or module layout.",
            "Grouping by demangled crate is heuristic; monomorphized code can be attributed to a caller or generic crate.",
            "Kuna unstructured control flow is retained as panic! placeholders and must not be executed.",
            "No compilation claim is made for generated pseudocode.",
        ],
    }
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps({"raw_count": sum(d["header"].get("count", 0)
                                        for d in raw_documents), "counts": dict(counts),
                      "omission_reasons": dict(omission_reasons),
                      "group_count": len(group_files.state)}, ensure_ascii=False), flush=True)
    if not count_matches_header or not closed_json_object:
        raise SystemExit("Raw JSON integrity check failed; see manifest.json and preserved raw output")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cohort", choices=["first-party", "code-small"], default="first-party")
    parser.add_argument("--max-size", type=int, default=4096)
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--seconds", type=int, default=2)
    parser.add_argument("--batch-size", type=int, default=256,
                        help="First-party addresses per resumable Kuna invocation")
    parser.add_argument("--process-only", action="store_true")
    parser.add_argument("--raw", type=pathlib.Path)
    parser.add_argument("--output", type=pathlib.Path, default=OUTPUT)
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if args.batch_size < 1:
        raise SystemExit("--batch-size must be positive")
    selection = first_party_addresses(args.max_size) if args.cohort == "first-party" else []
    if args.cohort == "first-party":
        (output / "selection.json").write_text(json.dumps({
            "policy": "Named first-party direct definitions; excludes closures, trait impls, duplicate names and addresses, and functions above max-size",
            "max_function_bytes": args.max_size,
            "selected_count": len(selection), "definitions": selection,
        }, indent=2, ensure_ascii=False) + "\n")
    batch_statuses = []
    if args.cohort == "first-party" and args.raw is None:
        batches = output / "batches"
        batches.mkdir(exist_ok=True)
        for number, start in enumerate(range(0, len(selection), args.batch_size)):
            subset = selection[start:start + args.batch_size]
            raw = batches / f"batch-{number:04d}.json"
            log = batches / f"batch-{number:04d}.stderr.log"
            status_path = batches / f"batch-{number:04d}.status.json"
            if status_path.exists():
                status = json.loads(status_path.read_text())
                batch_statuses.append(status)
                continue  # Preserve prior success, failure, and partial attempts.
            if args.process_only:
                continue
            command = command_for_batch(subset, args.jobs, args.seconds)
            status = {"batch": number, "address_count": len(subset),
                      "argv": command, "raw_json": str(raw.relative_to(ROOT)),
                      "stderr_log": str(log.relative_to(ROOT)),
                      "started_at_utc": datetime.now(timezone.utc).isoformat(),
                      "ended_at_utc": None, "elapsed_seconds": None,
                      "exit_code": None}
            status_path.write_text(json.dumps(status, indent=2) + "\n")
            started = time.monotonic()
            with raw.open("wb") as out, log.open("wb") as err:
                result = subprocess.run(command, stdout=out, stderr=err)
            status["ended_at_utc"] = datetime.now(timezone.utc).isoformat()
            status["elapsed_seconds"] = round(time.monotonic() - started, 3)
            status["exit_code"] = result.returncode
            status["raw_json_bytes"] = raw.stat().st_size
            status_path.write_text(json.dumps(status, indent=2) + "\n")
            batch_statuses.append(status)
            print(json.dumps({"batch": number, "returned_raw_bytes": raw.stat().st_size,
                              "elapsed_seconds": status["elapsed_seconds"],
                              "exit_code": result.returncode}), flush=True)
        raws = [ROOT / status["raw_json"] for status in batch_statuses
                if status.get("exit_code") == 0 and (ROOT / status["raw_json"]).stat().st_size]
    else:
        raw = args.raw.resolve() if args.raw else output / "kuna-rust-code-small.json"
        if not args.process_only:
            if raw.exists():
                raise SystemExit(f"Refusing to overwrite {raw}; use --process-only")
            command, _ = command_for(args.cohort, args.max_size, args.jobs, args.seconds)
            status = {"argv": command, "started_at_utc": datetime.now(timezone.utc).isoformat(),
                      "exit_code": None}
            started = time.monotonic()
            log = output / "kuna.stderr.log"
            with raw.open("wb") as out, log.open("wb") as err:
                result = subprocess.run(command, stdout=out, stderr=err)
            status.update({"ended_at_utc": datetime.now(timezone.utc).isoformat(),
                           "elapsed_seconds": round(time.monotonic() - started, 3),
                           "exit_code": result.returncode})
            (output / "command.json").write_text(json.dumps(status, indent=2) + "\n")
            if result.returncode:
                raise SystemExit(f"Kuna exited {result.returncode}; retained {raw} and {log}")
        raws = [raw]
    retry_raws = []
    retry_statuses = []
    for status_name in ("retry-timeouts.status.json", "retry-timeouts-serial.status.json"):
        retry_status = output / status_name
        if not retry_status.exists():
            continue
        retry = json.loads(retry_status.read_text())
        retry_statuses.append(retry)
        candidate = ROOT / retry["raw_json"]
        if retry.get("exit_code") == 0 and candidate.exists() and candidate.stat().st_size:
            retry_raws.append(candidate)
    process_raw(raws, output, args.cohort, selection, args.max_size,
                batch_statuses, retry_raws, retry_statuses)


if __name__ == "__main__":
    main()

"""Preserve Kuna's raw Rust renderings of large, symbol-backed Delta functions.

This deliberately retains failures and unstructured-control-flow placeholders.
It does not transform pseudocode into original or buildable Rust source.
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import argparse
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
INPUT = ROOT / "analysis/large-function-priorities.jsonl"
BINARY = ROOT / "Delta.app/Contents/MacOS/delta-app"
KUNA = ROOT / "tools/kuna-v1.906/kuna"
DEST = ROOT / "analysis/large-functions"
BATCH_SIZE = 64


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> None:
    DEST.mkdir(parents=True, exist_ok=True)
    (DEST / "batches").mkdir(exist_ok=True)
    (DEST / "rust-pseudocode").mkdir(exist_ok=True)

    rows = [json.loads(line) for line in INPUT.read_text().splitlines() if line]
    source_sha = digest(BINARY.read_bytes())
    addresses: dict[int, list[dict]] = {}
    for row in rows:
        assert row["artifact_sha256"] == source_sha, "input targets a different binary"
        address = int(row["address"], 16)
        addresses.setdefault(address, []).append(row)
    selected = list(addresses)

    results: dict[int, dict] = {}
    batches: list[dict] = []
    for batch_number, start in enumerate(range(0, len(selected), BATCH_SIZE)):
        subset = selected[start : start + BATCH_SIZE]
        argv = [str(KUNA), "decompile-all", str(BINARY)]
        for address in subset:
            argv.extend(["--addr", hex(address)])
        argv.extend([
            "--language", "rust", "--json", "--jobs", "2",
            "--max-fn-seconds", "2", "--option", "structsynth", "off",
        ])
        name = f"batch-{batch_number:03}"
        try:
            run = subprocess.run(argv, capture_output=True, timeout=600, check=False)
            out_bytes, err_bytes = run.stdout, run.stderr
            exit_code = run.returncode
            timed_out = False
        except subprocess.TimeoutExpired as error:
            out_bytes = error.stdout or b""
            err_bytes = error.stderr or b""
            exit_code = None
            timed_out = True
        (DEST / "batches" / f"{name}.json").write_bytes(out_bytes)
        (DEST / "batches" / f"{name}.log").write_bytes(err_bytes)
        batch_record = {
            "number": batch_number,
            "addresses": [hex(address) for address in subset],
            "argv": argv,
            "exit_code": exit_code,
            "timed_out": timed_out,
            "raw_json_sha256": digest(out_bytes),
            "raw_json_bytes": len(out_bytes),
            "stderr_sha256": digest(err_bytes),
            "stderr_bytes": len(err_bytes),
        }
        batches.append(batch_record)
        try:
            document = json.loads(out_bytes)
        except (ValueError, UnicodeDecodeError):
            reason = "batch timed out" if timed_out else "batch JSON unavailable"
            for address in subset:
                results[address] = {"error": reason, "code": "", "kuna_name": None}
            print(f"{name}: {reason}; selected={len(subset)}", flush=True)
            continue
        if document.get("language") != "rust-language":
            reason = f"unexpected language {document.get('language')!r}"
            for address in subset:
                results[address] = {"error": reason, "code": "", "kuna_name": None}
            print(f"{name}: {reason}; selected={len(subset)}", flush=True)
            continue
        returned = set()
        for item in document.get("functions", []):
            address = item.get("address")
            if not isinstance(address, int) or address not in subset:
                continue
            returned.add(address)
            results[address] = {
                "error": item.get("error"),
                "code": item.get("code") or "",
                "kuna_name": item.get("name"),
            }
        for address in subset:
            if address not in returned:
                results[address] = {"error": "selected address omitted by Kuna", "code": "", "kuna_name": None}
        print(f"{name}: exit={exit_code} returned={len(returned)}/{len(subset)}", flush=True)

    records = []
    for address in selected:
        source_rows = addresses[address]
        selected_row = source_rows[0]
        result = results[address]
        code = result["code"]
        path = None
        if code:
            path = f"rust-pseudocode/{address:016x}.rs"
            preface = (
                "// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.\n"
                f"// Binary SHA-256: {source_sha}\n"
                f"// Address: {hex(address)}\n"
                f"// Symbol: {selected_row['symbol']}\n"
                f"// Demangled: {selected_row['demangled']}\n\n"
            )
            (DEST / path).write_text(preface + code)
        records.append({
            "address": hex(address),
            "symbols": [row["symbol"] for row in source_rows],
            "demangled": [row["demangled"] for row in source_rows],
            "binary_function_bytes": selected_row["bytes"],
            "kuna_name": result["kuna_name"],
            "file": path,
            "body_bytes": len(code.encode()),
            "body_sha256": digest(code.encode()) if code else None,
            "panic_placeholders": code.count('panic!("kuna: unstructured goto'),
            "error": result["error"],
        })
    summary = {
        "binary": str(BINARY),
        "binary_sha256": source_sha,
        "input": str(INPUT),
        "input_sha256": digest(INPUT.read_bytes()),
        "kuna_executable": str(KUNA),
        "kuna_sha256": digest(KUNA.read_bytes()),
        "kuna_version": "1.906",
        "requested_rows": len(rows),
        "unique_addresses": len(selected),
        "returned_bodies": sum(bool(record["file"]) for record in records),
        "errors": sum(bool(record["error"]) for record in records),
        "panic_placeholders": sum(record["panic_placeholders"] for record in records),
        "batches": batches,
        "functions": records,
    }
    (DEST / "manifest.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({key: summary[key] for key in (
        "requested_rows", "unique_addresses", "returned_bodies", "errors", "panic_placeholders"
    )}), flush=True)


def retry(budget_seconds: int, limit: int, jobs: int) -> None:
    """Revisit bounded per-function timeouts without changing baseline records."""
    baseline = json.loads((DEST / "manifest.json").read_text())
    candidates = [row for row in baseline["functions"]
                  if row["error"] and "budget exceeded" in str(row["error"])]
    if limit == 0:
        limit = len(candidates)
    # Distinct first-party crates before another function from the same crate.
    by_crate: dict[str, list[dict]] = {}
    for row in sorted(candidates, key=lambda row: -row["binary_function_bytes"]):
        path = row["demangled"][0]
        crate = path.split("::", 1)[0].lstrip("<")
        by_crate.setdefault(crate, []).append(row)
    selected: list[dict] = []
    while len(selected) < limit and any(by_crate.values()):
        for group in by_crate.values():
            if group and len(selected) < limit:
                selected.append(group.pop(0))
    dest = DEST / f"retry-{budget_seconds}s"
    dest.mkdir(exist_ok=True)
    (dest / "rust-pseudocode").mkdir(exist_ok=True)
    attempts: list[dict] = []
    batches: list[dict] = []
    for batch_number, start in enumerate(range(0, len(selected), 16)):
        subset = selected[start:start + 16]
        addresses = [int(row["address"], 16) for row in subset]
        argv = [str(KUNA), "decompile-all", str(BINARY)]
        for address in addresses:
            argv.extend(["--addr", hex(address)])
        argv.extend(["--language", "rust", "--json", "--jobs", str(jobs),
                     "--max-fn-seconds", str(budget_seconds), "--option", "structsynth", "off"])
        name = f"batch-{batch_number:03}"
        try:
            run = subprocess.run(argv, capture_output=True, timeout=600, check=False)
            out_bytes, err_bytes, exit_code = run.stdout, run.stderr, run.returncode
            timed_out = False
        except subprocess.TimeoutExpired as error:
            out_bytes, err_bytes, exit_code = error.stdout or b"", error.stderr or b"", None
            timed_out = True
        (dest / (name + ".json")).write_bytes(out_bytes)
        (dest / (name + ".log")).write_bytes(err_bytes)
        batches.append({
            "number": batch_number,
            "addresses": [hex(address) for address in addresses],
            "argv": argv,
            "environment_overrides": {},
            "exit_code": exit_code,
            "timed_out": timed_out,
            "raw_json_sha256": digest(out_bytes),
            "raw_json_bytes": len(out_bytes),
            "stderr_sha256": digest(err_bytes),
            "stderr_bytes": len(err_bytes),
        })
        try:
            document = json.loads(out_bytes)
            if document.get("language") != "rust-language":
                raise ValueError(f"unexpected language: {document.get('language')!r}")
            returned = {item["address"]: item for item in document.get("functions", [])}
        except (ValueError, UnicodeDecodeError, KeyError) as error:
            returned = {}
            batch_error = str(error)
        else:
            batch_error = None
        for row, address in zip(subset, addresses):
            item = returned.get(address, {})
            code = item.get("code") or ""
            file = None
            if code:
                file = f"rust-pseudocode/{address:016x}.rs"
                header = (
                    "// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.\n"
                    f"// Binary SHA-256: {baseline['binary_sha256']}\n"
                    f"// Address: {hex(address)}; symbol: {row['symbols'][0]}\n\n"
                )
                (dest / file).write_text(header + code)
            attempts.append({
                "address": row["address"], "baseline_error": row["error"],
                "binary_function_bytes": row["binary_function_bytes"],
                "batch": name, "batch_exit_code": exit_code,
                "batch_json_sha256": digest(out_bytes), "batch_error": batch_error,
                "retry_error": item.get("error") or ("function missing from batch" if not item else None),
                "file": file, "body_bytes": len(code.encode()),
                "body_sha256": digest(code.encode()) if code else None,
                "panic_placeholders": code.count('panic!("kuna: unstructured goto'),
            })
        print(f"retry {name}: returned={len(returned)}/{len(subset)} recovered={sum(bool(x['code']) for x in returned.values())}", flush=True)
    manifest = {
        "binary_sha256": baseline["binary_sha256"],
        "original_manifest_sha256": digest((DEST / "manifest.json").read_bytes()),
        "budget_seconds": budget_seconds, "jobs": jobs,
        "available_timeout_candidates": len(candidates),
        "attempted": len(attempts),
        "recovered_bodies": sum(bool(item["file"]) for item in attempts),
        "errors": sum(bool(item["retry_error"]) for item in attempts),
        "panic_placeholders": sum(item["panic_placeholders"] for item in attempts),
        "batches": batches,
        "attempts": attempts,
    }
    (dest / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({key: manifest[key] for key in (
        "available_timeout_candidates", "attempted", "recovered_bodies", "errors", "panic_placeholders"
    )}), flush=True)


def combine(budget_seconds: int) -> None:
    """Index the best available rendering while retaining both passes."""
    baseline_path = DEST / "manifest.json"
    retry_path = DEST / f"retry-{budget_seconds}s/manifest.json"
    baseline = json.loads(baseline_path.read_text())
    retry_manifest = json.loads(retry_path.read_text())
    if retry_manifest["original_manifest_sha256"] != digest(baseline_path.read_bytes()):
        raise ValueError("retry manifest targets a different baseline")
    retries = {int(row["address"], 16): row for row in retry_manifest["attempts"]}
    if len(retries) != len(retry_manifest["attempts"]):
        raise ValueError("duplicate retry addresses")
    timeout_addresses = {
        int(row["address"], 16) for row in baseline["functions"]
        if row["error"] and "budget exceeded" in str(row["error"])
    }
    if set(retries) != timeout_addresses:
        raise ValueError("the retry did not attempt every baseline watchdog timeout")
    records = []
    for row in baseline["functions"]:
        address = int(row["address"], 16)
        attempt = retries.get(address)
        retry_file = f"retry-{budget_seconds}s/{attempt['file']}" if attempt and attempt["file"] else None
        if retry_file and not attempt["retry_error"]:
            best_file, best_pass = retry_file, f"retry-{budget_seconds}s"
            best_hash = attempt["body_sha256"]
            best_size = attempt["body_bytes"]
            best_placeholders = attempt["panic_placeholders"]
            effective_error = None
        elif row["file"] and not row["error"]:
            best_file, best_pass = row["file"], "baseline"
            best_hash = row["body_sha256"]
            best_size = row["body_bytes"]
            best_placeholders = row["panic_placeholders"]
            effective_error = None
        else:
            best_file, best_pass = None, None
            best_hash, best_size, best_placeholders = None, 0, 0
            effective_error = attempt["retry_error"] if attempt else row["error"]
        records.append({
            "address": row["address"],
            "symbols": row["symbols"],
            "demangled": row["demangled"],
            "binary_function_bytes": row["binary_function_bytes"],
            "best_file": best_file,
            "best_pass": best_pass,
            "best_body_sha256": best_hash,
            "best_body_bytes": best_size,
            "best_panic_placeholders": best_placeholders,
            "effective_error": effective_error,
            "baseline_file": row["file"],
            "baseline_error": row["error"],
            "retry_file": retry_file,
            "retry_error": attempt["retry_error"] if attempt else None,
        })
    summary = {
        "binary": baseline["binary"],
        "binary_sha256": baseline["binary_sha256"],
        "baseline_manifest": "manifest.json",
        "baseline_manifest_sha256": digest(baseline_path.read_bytes()),
        "retry_manifest": f"retry-{budget_seconds}s/manifest.json",
        "retry_manifest_sha256": digest(retry_path.read_bytes()),
        "unique_addresses": len(records),
        "effective_bodies": sum(bool(row["best_file"]) for row in records),
        "effective_errors": sum(bool(row["effective_error"]) for row in records),
        "effective_panic_placeholders": sum(row["best_panic_placeholders"] for row in records),
        "baseline_bodies": baseline["returned_bodies"],
        "recovered_by_retry": sum(row["best_pass"] == f"retry-{budget_seconds}s" for row in records),
        "functions": records,
    }
    (DEST / "combined-manifest.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({key: summary[key] for key in (
        "unique_addresses", "effective_bodies", "effective_errors", "effective_panic_placeholders",
        "recovered_by_retry"
    )}), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--retry-seconds", type=int, default=None)
    parser.add_argument("--retry-limit", type=int, default=0,
                        help="maximum retries; 0 retries every watchdog timeout")
    parser.add_argument("--retry-jobs", type=int, default=2)
    parser.add_argument("--combine", action="store_true")
    opts = parser.parse_args()
    if opts.combine:
        combine(opts.retry_seconds or 8)
    elif opts.retry_seconds is None:
        main()
    else:
        retry(opts.retry_seconds, opts.retry_limit, opts.retry_jobs)

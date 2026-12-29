#!/usr/bin/env python3
"""Retain workspace checks with source snapshots and explicit kache usage.

These checks validate the current bounded reconstruction, not complete DeltaDB
compatibility. Concurrent edits are detected and reported instead of hidden.
"""
import argparse
import datetime
import hashlib
import json
import os
import pathlib
import subprocess
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def snapshot():
    paths = set((ROOT / "recovered").rglob("*.rs"))
    paths.update((ROOT / "recovered").rglob("Cargo.toml"))
    paths.update(ROOT / name for name in ("Cargo.toml", "Cargo.lock", ".cargo/config.toml"))
    paths.update((ROOT / "tools").glob("native_oracle*.*"))
    paths.update(path for path in (ROOT / "analysis/design/oracle").glob("*receipt.json")
                 if path.name != "rust-compare-receipt.json")
    return {str(path.relative_to(ROOT)): digest(path) for path in sorted(paths) if path.is_file()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=pathlib.Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    if not out.is_relative_to(ROOT) or out.exists():
        raise SystemExit("Select a new output directory inside this workspace")
    out.mkdir(parents=True)
    wrapper = pathlib.Path.home() / ".cargo/bin/kache"
    if not wrapper.exists():
        raise SystemExit("Required kache wrapper is unavailable")
    environment = dict(os.environ, RUSTC_WRAPPER=str(wrapper))
    commands = [
        [str(wrapper), "--version"],
        ["cargo", "test", "--workspace", "--offline"],
        ["cargo", "fmt", "--all", "--", "--check"],
        ["python3", "tools/native_oracle_compare.py"],
        ["python3", "tools/build_design_map.py"],
    ]
    before = snapshot()
    checks = []
    for index, command in enumerate(commands):
        log = out / f"{index:02d}.log"
        started = datetime.datetime.now(datetime.timezone.utc).isoformat()
        clock = time.monotonic()
        with log.open("wb") as output:
            result = subprocess.run(command, cwd=ROOT, env=environment,
                                    stdout=output, stderr=subprocess.STDOUT)
        checks.append({"argv": command, "exit_code": result.returncode,
                       "started_at": started, "elapsed_seconds": round(time.monotonic() - clock, 3),
                       "log": str(log.relative_to(ROOT)), "log_sha256": digest(log)})
        print(json.dumps({"command": command, "exit_code": result.returncode,
                          "log": str(log.relative_to(ROOT))}), flush=True)
    after = snapshot()
    changed = [path for path in sorted(set(before) | set(after)) if before.get(path) != after.get(path)]
    receipt = {"scope": "Checks of the bounded Rust recovery and recorded original-code vectors",
               "producer_sha256": digest(pathlib.Path(__file__)),
               "rustc_wrapper": str(wrapper), "before": before, "after": after,
               "source_snapshot_stable": not changed, "concurrent_changes": changed,
               "checks": checks,
               "passed": not changed and all(check["exit_code"] == 0 for check in checks)}
    destination = out / "receipt.json"
    destination.write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"receipt": str(destination.relative_to(ROOT)), "passed": receipt["passed"],
                      "source_snapshot_stable": not changed, "concurrent_changes": changed}), flush=True)
    if not receipt["passed"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Focused C/assembly evidence with a shared lock and preserved provenance.

This is analysis tooling, not recovered DeltaDB implementation. All callers
share one native-analysis slot to bound CPU and memory on the 16 GiB host.
"""
import argparse
import fcntl
import hashlib
import json
import pathlib
import subprocess
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
TARGET = ROOT / "Delta.app/Contents/MacOS/delta-app"
KUNA = ROOT / "tools/kuna-v1.906/kuna"
EXPECTED = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(4 * 1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out", type=pathlib.Path, required=True)
    p.add_argument("--addresses", nargs="+", required=True)
    p.add_argument("--seconds", type=int, default=15)
    p.add_argument("--language", choices=["c", "rust"], default="c")
    p.add_argument("--assembly", action="store_true")
    p.add_argument("--bytes", type=int, default=1024)
    a = p.parse_args()
    out = a.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    assert out.is_relative_to(ROOT), "Select an output directory in this workspace"
    assert digest(TARGET) == EXPECTED, "Selected executable changed"
    commands = []
    if a.assembly:
        for address in a.addresses:
            commands.append((address.removeprefix("0x") + ".assembly", [
                str(KUNA), "disassemble", str(TARGET), address, "--addr", "--bytes", str(a.bytes), "--json"]))
    else:
        command = [str(KUNA), "decompile-all", str(TARGET)]
        for address in a.addresses:
            int(address, 16)
            command.extend(["--addr", address])
        command.extend(["--language", a.language, "--json", "--jobs", "2",
                        "--max-fn-seconds", str(a.seconds), "--option", "structsynth", "off"])
        commands.append(("functions", command))
    lock = ROOT / "analysis/design/.native-analysis.lock"
    lock.parent.mkdir(parents=True, exist_ok=True)
    for name, command in commands:
        raw = out / (name + ".json")
        receipt = out / (name + ".receipt.json")
        if raw.exists() or receipt.exists():
            raise SystemExit(f"Refusing to overwrite {raw}; choose a new output directory")
        print(f"Waiting for native analysis slot: {out.name}", flush=True)
        with lock.open("a+") as handle:
            fcntl.flock(handle, fcntl.LOCK_EX)
            started = time.monotonic()
            print(f"Analyzing {len(a.addresses)} address(es): {out.name}", flush=True)
            with raw.open("wb") as stdout, (out / (name + ".stderr.log")).open("wb") as stderr:
                result = subprocess.run(command, stdout=stdout, stderr=stderr)
            elapsed = time.monotonic() - started
        record = {"argv": command, "exit_code": result.returncode, "elapsed_seconds": elapsed,
                  "target_sha256": EXPECTED, "kuna_sha256": digest(KUNA),
                  "raw_file": str(raw.relative_to(ROOT)), "raw_sha256": digest(raw)}
        receipt.write_text(json.dumps(record, indent=2) + "\n")
        if raw.stat().st_size:
            document = json.loads(raw.read_text())
            if not a.assembly:
                for fn in document.get("functions", []):
                    code = fn.get("code")
                    if code:
                        suffix = "c" if a.language == "c" else "rs"
                        path = out / (fn["address_hex"].removeprefix("0x") + "." + suffix)
                        path.write_text(f"// Generated {a.language} pseudocode; not original source.\n"
                                        f"// Address: {fn['address_hex']}; input SHA-256: {EXPECTED}\n" + code + "\n")
                print(json.dumps({"returned": document.get("count"),
                                  "bodies": sum(bool(fn.get("code")) for fn in document.get("functions", [])),
                                  "errors": [{"address": fn.get("address_hex"), "error": fn.get("error")}
                                             for fn in document.get("functions", []) if fn.get("error")],
                                  "elapsed_seconds": round(elapsed, 2)}), flush=True)
        if result.returncode:
            print(f"Kuna exited {result.returncode}; raw evidence retained at {raw}", flush=True)


if __name__ == "__main__":
    main()

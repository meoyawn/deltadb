#!/usr/bin/env python3
"""Verify/run original HistoryDeltaBatch::causal_parent no-match path."""
import hashlib
import json
import pathlib
import platform
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "analysis/design/oracle"
SOURCE = ROOT / "Delta.app/Contents/MacOS/delta-app"
SHA = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"
ADDRESS, OFFSET, SIZE = 0x105D7726C, 98005612, 376


def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for b in iter(lambda: f.read(4 * 1024 * 1024), b""):
            h.update(b)
    return h.hexdigest()


def main():
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Requires arm64 macOS")
    if sha(SOURCE) != SHA:
        raise SystemExit("Original binary hash mismatch")
    with SOURCE.open("rb") as f:
        f.seek(OFFSET)
        code = f.read(SIZE)
    asm_path = ROOT / "analysis/design/causal/batch-asm12/105d7726c.assembly.json"
    ins = [i for i in json.loads(asm_path.read_text())["instructions"]
           if ADDRESS <= i["address"] < ADDRESS + SIZE]
    if len(ins) != SIZE // 4 or b"".join(bytes.fromhex(i["bytes"]) for i in ins) != code:
        raise SystemExit("Code/disassembly mismatch")
    external = [i["address_hex"] + " " + i["text"] for i in ins
                if i["mnemonic"] in ("bl", "blr", "br", "adr", "adrp")]
    harness = ROOT / "tools/native_oracle_causal_parent.c"
    binary = OUT / "native_oracle_causal_parent"
    subprocess.run(["clang", "-O2", "-Wall", "-Wextra", "-arch", "arm64",
                    str(harness), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary), str(SOURCE)], text=True, capture_output=True)
    cases = []
    for line in result.stdout.splitlines():
        scenario, *fields = line.split("\t")
        values = {k: int(v) for k, v in (field.split("=", 1) for field in fields)}
        cases.append({"scenario": scenario, **values})
    receipt = {"original_binary": str(SOURCE.relative_to(ROOT)), "original_sha256": SHA,
               "function": "HistoryDeltaBatch::causal_parent", "address": hex(ADDRESS),
               "file_offset": OFFSET, "code_size": SIZE, "code_sha256": hashlib.sha256(code).hexdigest(),
               "assembly": str(asm_path.relative_to(ROOT)),
               "scope": "Empty events or sign-bit-tagged events; no matching parent event or allocation path.",
               "external_calls_present_but_not_taken": external,
               "harness_sha256": sha(harness), "harness_binary_sha256": sha(binary),
               "exit_code": result.returncode, "cases": cases, "stderr": result.stderr}
    (OUT / "causal-parent-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("Original causal parent no-match:", len(cases), "cases; exit", result.returncode)
    sys.stderr.write(result.stderr)
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

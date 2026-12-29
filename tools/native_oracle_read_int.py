#!/usr/bin/env python3
"""Run original read_int::<u64> on valid signed-positive/unsigned inputs."""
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
ADDRESS, OFFSET, SIZE = 0x105D9FAA8, 98171560, 636


def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(4 * 1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def main():
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Requires arm64 macOS")
    if sha(SOURCE) != SHA:
        raise SystemExit("Original binary hash mismatch")
    with SOURCE.open("rb") as f:
        f.seek(OFFSET)
        code = f.read(SIZE)
    asm_path = OUT / "read-int-asm-01/105d9faa8.assembly.json"
    ins = json.loads(asm_path.read_text())["instructions"]
    if len(ins) != SIZE // 4 or b"".join(bytes.fromhex(i["bytes"]) for i in ins) != code:
        raise SystemExit("Code/disassembly mismatch")
    external = [i["address_hex"] + " " + i["text"] for i in ins
                if i["mnemonic"] in ("bl", "blr", "br", "adr", "adrp")]
    harness = ROOT / "tools/native_oracle_read_int.c"
    binary = OUT / "native_oracle_read_int"
    subprocess.run(["clang", "-O2", "-Wall", "-Wextra", "-arch", "arm64",
                    str(harness), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary), str(SOURCE)], text=True, capture_output=True)
    cases = []
    for line in result.stdout.splitlines():
        values = dict(field.split("=", 1) for field in line.split("\t"))
        cases.append({"scenario": values["scenario"], "input_hex": values["input"],
                      **{key: int(values[key]) for key in ("tag", "value", "consumed", "remaining")}})
    receipt = {"original_binary": str(SOURCE.relative_to(ROOT)), "original_sha256": SHA,
               "function": "rmp::decode::read_int::<u64>", "address": hex(ADDRESS),
               "file_offset": OFFSET, "code_size": SIZE, "code_sha256": hashlib.sha256(code).hexdigest(),
               "assembly": str(asm_path.relative_to(ROOT)),
               "scope": "Only valid positive fixint, unsigned cc-cf, and nonnegative signed d0-d3; error paths with ADRP references excluded.",
               "external_calls_present_but_not_taken": external,
               "harness_sha256": sha(harness), "harness_binary_sha256": sha(binary),
               "exit_code": result.returncode, "cases": cases, "stderr": result.stderr}
    (OUT / "read-int-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("Original read_int::<u64>:", len(cases), "cases; exit", result.returncode)
    sys.stderr.write(result.stderr)
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

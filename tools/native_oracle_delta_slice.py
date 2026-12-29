#!/usr/bin/env python3
"""Execute original DeltaId slice comparison on paths avoiding memcmp."""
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
ADDRESS, OFFSET, SIZE = 0x100912498, 9512088, 200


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
    asm_path = OUT / "delta-slice-asm-01/100912498.assembly.json"
    ins = json.loads(asm_path.read_text())["instructions"]
    if len(ins) != SIZE // 4 or b"".join(bytes.fromhex(i["bytes"]) for i in ins) != code:
        raise SystemExit("Code/disassembly mismatch")
    external = [i["address_hex"] + " " + i["text"] for i in ins
                if i["mnemonic"] in ("bl", "blr", "br", "adr", "adrp")]
    harness = ROOT / "tools/native_oracle_delta_slice.c"
    binary = OUT / "native_oracle_delta_slice"
    subprocess.run(["clang", "-O2", "-Wall", "-Wextra", "-arch", "arm64",
                    str(harness), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary), str(SOURCE)], text=True, capture_output=True)
    cases = []
    for line in result.stdout.splitlines():
        values = dict(field.split("=", 1) for field in line.split("\t"))
        cases.append({"scenario": values.pop("scenario"),
                      **{key: int(value) for key, value in values.items()}})
    receipt = {"original_binary": str(SOURCE.relative_to(ROOT)), "original_sha256": SHA,
               "function": "<DeltaId as SliceOrd>::compare", "address": hex(ADDRESS),
               "file_offset": OFFSET, "code_size": SIZE, "code_sha256": hashlib.sha256(code).hexdigest(),
               "assembly": str(asm_path.relative_to(ROOT)),
               "scope": "Only zero-minimum-length or first DeltaId counter/tag differences; no memcmp call reached.",
               "external_calls_present_but_not_taken": external,
               "harness_sha256": sha(harness), "harness_binary_sha256": sha(binary),
               "exit_code": result.returncode, "cases": cases, "stderr": result.stderr}
    (OUT / "delta-slice-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("Original DeltaId slice ordering:", len(cases), "cases; exit", result.returncode)
    sys.stderr.write(result.stderr)
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Verify original code spans, run them on arm64 macOS, save an audit receipt."""
import hashlib
import json
import pathlib
import platform
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT / "Delta.app/Contents/MacOS/delta-app"
OUT = ROOT / "analysis/design/oracle"
EXPECTED_SOURCE_SHA256 = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"
FUNCTIONS = (
    ("ActorId::eq", 0x1013C261C, 20719132, 104),
    ("DeltaId::eq", 0x10618DFA8, 102293416, 120),
)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Original arm64 machine code requires arm64 macOS")
    start = time.time()
    with SOURCE.open("rb") as f:
        full_hash = hashlib.sha256()
        while True:
            chunk = f.read(4 * 1024 * 1024)
            if not chunk:
                break
            full_hash.update(chunk)
        if full_hash.hexdigest() != EXPECTED_SOURCE_SHA256:
            raise SystemExit("Original binary SHA-256 mismatch")
        spans = []
        for name, address, offset, size in FUNCTIONS:
            f.seek(offset)
            code = f.read(size)
            if len(code) != size:
                raise SystemExit("Truncated code span for " + name)
            path = OUT / "id-eq-asm-01" / (format(address, "x") + ".assembly.json")
            evidence = json.loads(path.read_text())
            instructions = [i for i in evidence["instructions"]
                            if address <= i["address"] < address + size]
            if len(instructions) * 4 != size:
                raise SystemExit("Instruction count mismatch for " + name)
            disassembled_bytes = b"".join(bytes.fromhex(i["bytes"]) for i in instructions)
            if disassembled_bytes != code:
                raise SystemExit("Disassembly/source-byte mismatch for " + name)
            for i in instructions:
                mnemonic = i["mnemonic"]
                if mnemonic in ("bl", "blr", "br", "adr", "adrp"):
                    raise SystemExit("External or PC-relative instruction in " + name)
                if mnemonic.startswith("b.") or mnemonic in ("b", "cbz", "cbnz", "tbz", "tbnz"):
                    # Branch target is the final operand in Kuna's disassembly.
                    target = int(i["operands"].split(",")[-1].strip(), 16)
                    if not (address <= target < address + size):
                        raise SystemExit("Branch exits code span in " + name)
            spans.append({"name": name, "address": hex(address), "file_offset": offset,
                          "size": size, "sha256": digest(code),
                          "assembly": str(path.relative_to(ROOT))})
    binary = OUT / "native_oracle_ids"
    subprocess.run(["clang", "-O2", "-Wall", "-Wextra", "-arch", "arm64",
                    str(ROOT / "tools/native_oracle_ids.c"), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary), str(SOURCE)], capture_output=True, text=True)
    cases = []
    for line in result.stdout.splitlines():
        subject, scenario, actual, expected, left_hex, right_hex = line.split("\t")
        cases.append({"subject": subject, "scenario": scenario,
                      "actual": bool(int(actual)), "expected": bool(int(expected)),
                      "left_hex": left_hex, "right_hex": right_hex})
    receipt = {"original_binary": str(SOURCE.relative_to(ROOT)),
               "original_sha256": full_hash.hexdigest(), "functions": spans,
               "harness_sha256": digest((ROOT / "tools/native_oracle_ids.c").read_bytes()),
               "harness_binary_sha256": digest(binary.read_bytes()),
               "command": [str(binary.relative_to(ROOT)), str(SOURCE.relative_to(ROOT))],
               "exit_code": result.returncode, "cases": cases, "stdout": result.stdout,
               "stderr": result.stderr, "elapsed_seconds": round(time.time() - start, 3)}
    (OUT / "id-eq-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    sys.stdout.write(result.stdout)
    sys.stderr.write(result.stderr)
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

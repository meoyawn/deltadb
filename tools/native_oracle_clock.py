#!/usr/bin/env python3
"""Execute original Clock::next/observe on their uncontended machine-code path."""
import hashlib
import json
import pathlib
import platform
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT / "Delta.app/Contents/MacOS/delta-app"
OUT = ROOT / "analysis/design/oracle"
SHA = "50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa"
FUNCTIONS = ((0x10629D57C, 103404924, 144, "next", "clock-asm-01"),
             (0x10629D60C, 103405068, 164, "observe", "clock-asm-01"),
             (0x10629D6B0, 103405232, 220, "reserve", "clock-reserve-asm-01"))


def hash_file(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(4 * 1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def main():
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Requires arm64 macOS")
    if hash_file(SOURCE) != SHA:
        raise SystemExit("Original Mach-O hash mismatch")
    records = []
    with SOURCE.open("rb") as f:
        for address, offset, size, name, asm_dir in FUNCTIONS:
            f.seek(offset)
            code = f.read(size)
            asm_path = OUT / asm_dir / (format(address, "x") + ".assembly.json")
            instructions = [i for i in json.loads(asm_path.read_text())["instructions"]
                            if address <= i["address"] < address + size]
            if len(instructions) != size // 4 or \
                    b"".join(bytes.fromhex(i["bytes"]) for i in instructions) != code:
                raise SystemExit("Code and independent disassembly differ for " + name)
            external = [i["address_hex"] + " " + i["text"] for i in instructions
                        if i["mnemonic"] in ("bl", "blr", "br", "adr", "adrp") or
                        (i["mnemonic"] in ("b", "cbz", "cbnz", "tbz", "tbnz") or
                         i["mnemonic"].startswith("b.")) and
                        not address <= int(i["operands"].split(",")[-1].strip(), 16) < address + size]
            records.append({"function": name, "address": hex(address), "file_offset": offset,
                            "code_size": size, "code_sha256": hashlib.sha256(code).hexdigest(),
                            "assembly": str(asm_path.relative_to(ROOT)),
                            "outside_calls_or_branches": external})
    binary = OUT / "native_oracle_clock"
    harness = ROOT / "tools/native_oracle_clock.c"
    subprocess.run(["clang", "-O2", "-Wall", "-Wextra", "-arch", "arm64",
                    str(harness), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary), str(SOURCE)], text=True, capture_output=True)
    receipt = {"original_binary": str(SOURCE.relative_to(ROOT)), "original_sha256": SHA,
               "scope": "Only lock-initially-zero, single-threaded path; external branches remain in copied code and are never taken in these cases.",
               "functions": records, "harness_sha256": hash_file(harness),
               "harness_binary_sha256": hash_file(binary), "exit_code": result.returncode,
               "stdout": result.stdout, "stderr": result.stderr}
    (OUT / "clock-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    sys.stdout.write(result.stdout)
    sys.stderr.write(result.stderr)
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

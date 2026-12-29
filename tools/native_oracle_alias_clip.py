#!/usr/bin/env python3
"""Verify/run original alias_span::clip_at_range for edge vectors."""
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
ADDRESS, OFFSET, SIZE = 0x10618D620, 102290976, 76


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
    asm_path = OUT / "alias-clip-asm-01/10618d620.assembly.json"
    ins = json.loads(asm_path.read_text())["instructions"]
    if len(ins) != SIZE // 4 or b"".join(bytes.fromhex(i["bytes"]) for i in ins) != code:
        raise SystemExit("Code/disassembly mismatch")
    for i in ins:
        if i["mnemonic"] in ("bl", "blr", "br", "adr", "adrp"):
            raise SystemExit("External or PC-relative instruction")
        if i["mnemonic"].startswith("b.") or i["mnemonic"] in ("b", "cbz", "cbnz", "tbz", "tbnz"):
            target = int(i["operands"].split(",")[-1].strip(), 16)
            if not ADDRESS <= target < ADDRESS + SIZE:
                raise SystemExit("Branch exits function span")
    harness = ROOT / "tools/native_oracle_alias_clip.c"
    binary = OUT / "native_oracle_alias_clip"
    subprocess.run(["clang", "-O2", "-Wall", "-Wextra", "-arch", "arm64",
                    str(harness), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary), str(SOURCE)], text=True, capture_output=True)
    cases = []
    for line in result.stdout.splitlines():
        scenario, *fields = line.split("\t")
        values = {k: int(v) for k, v in (field.split("=", 1) for field in fields)}
        cases.append({"scenario": scenario, **values})
    receipt = {"original_binary": str(SOURCE.relative_to(ROOT)), "original_sha256": SHA,
               "function": "fragment_index::alias_span::clip_at_range", "address": hex(ADDRESS),
               "file_offset": OFFSET, "code_size": SIZE, "code_sha256": hashlib.sha256(code).hexdigest(),
               "assembly": str(asm_path.relative_to(ROOT)),
               "harness_sha256": sha(harness), "harness_binary_sha256": sha(binary),
               "exit_code": result.returncode, "cases": cases, "stderr": result.stderr}
    (OUT / "alias-clip-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("Original alias clipping:", len(cases), "cases; exit", result.returncode)
    sys.stderr.write(result.stderr)
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

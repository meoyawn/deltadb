"""Export only symbol-attested delta:: CLI functions through Kuna's Rust renderer.

The output is unsafe decompiler pseudocode. It is not the app's original Rust
and may contain explicit panic placeholders where Kuna cannot structure a goto.
"""

import json
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
BINARY = ROOT / "Delta.app/Contents/MacOS/delta"
KUNA = ROOT / "tools/kuna-v1.906/kuna"
SYMBOLS = ROOT / "analysis/cli/symbols.tsv"
OUTPUT = ROOT / "analysis/cli/rust-pseudocode"
OUTPUT.mkdir(exist_ok=True)

records = []
for line in SYMBOLS.read_text().splitlines():
    address, kind, raw, name = line.split("\t", 3)
    if name.startswith("delta::") and kind.lower() == "t":
        records.append((address, name))

manifest = []
for address, name in records:
    result = subprocess.run(
        [str(KUNA), "decompile", str(BINARY), "0x" + address, "--addr", "--language", "rust"],
        text=True,
        capture_output=True,
        timeout=90,
        check=False,
    )
    path = OUTPUT / (address + ".rs")
    preface = (
        "// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.\n"
        "// This is neither original source nor necessarily valid/complete Rust.\n"
        f"// Address: 0x{address}; symbol: {name}\n\n"
    )
    path.write_text(preface + result.stdout)
    if result.stderr:
        (OUTPUT / (address + ".log")).write_text(result.stderr)
    manifest.append({
        "address": "0x" + address,
        "symbol": name,
        "file": path.name,
        "exit_code": result.returncode,
        "bytes": len(result.stdout.encode()),
        "panic_placeholders": result.stdout.count('panic!("kuna: unstructured goto'),
        "stderr": result.stderr.strip(),
    })

(OUTPUT / "manifest.json").write_text(json.dumps({
    "binary": str(BINARY),
    "kuna_version": "1.906",
    "renderer": "one-function --language rust",
    "functions": manifest,
}, indent=2) + "\n")
print(json.dumps({
    "selected_functions": len(manifest),
    "rendered": sum(x["exit_code"] == 0 for x in manifest),
    "panic_placeholders": sum(x["panic_placeholders"] for x in manifest),
}, indent=2))

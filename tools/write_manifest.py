#!/usr/bin/env python3
"""Summarize retained artifacts without treating decompilation as original source."""
import hashlib
import json
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[1]


def read(relative):
    path = ROOT / relative
    return json.loads(path.read_text()) if path.exists() else None


def version(command):
    return subprocess.check_output(command, cwd=ROOT, text=True).strip()


inputs = []
for name in ("delta-app", "delta", "delta-pty-helper"):
    data = read(f"analysis/inventory/{name}/summary.json")
    if data:
        path = ROOT / data["artifact"]
        actual_hash = hashlib.sha256(path.read_bytes()).hexdigest()
        assert actual_hash == data["sha256"], f"input changed: {path}"
        inputs.append({key: data[key] for key in (
            "artifact", "bytes", "sha256", "function_records", "unique_function_addresses",
            "source_path_strings")})

selected = {}
for language, directory in (("rust", "rust-pseudocode"), ("c", "c-pseudocode")):
    data = read(f"analysis/decompiled/delta-app/{directory}/manifest.json")
    if data:
        selected[language] = {key: value for key, value in data.items() if key != "functions"}

dependency_hints = []
for binary in ("delta-app", "delta"):
    path = f"analysis/dependency-hints/{binary}.json"
    data = read(path)
    if data:
        dependency_hints.append({"path": path, **{key: data[key] for key in (
            "artifact", "artifact_sha256", "package_version_pairs", "occurrences")}})

manifest = {
    "date": "2026-10-18",
    "result_kind": "Binary-derived pseudocode, evidence, and bounded hand-translated Rust crates",
    "original_source_recovered": False,
    "working_desktop_app_reconstructed": False,
    "inputs": inputs,
    "tools": {"rea": "6.7.0", "kuna": version([str(ROOT / "tools/kuna-v1.906/kuna"), "--version"]),
              "kache": version(["kache", "--version"]), "rustc": version(["rustc", "--version"]),
              "cargo": version(["cargo", "--version"])},
    "main_selected_decompilation": selected,
    "broader_first_party_decompilation": read("analysis/full-app/manifest.json"),
    "larger_function_decompilation": read("analysis/large-functions/manifest.json"),
    "larger_function_combined_decompilation": read("analysis/large-functions/combined-manifest.json"),
    "interrupted_job_recovery": read("analysis/full-app/chunk-recovery/manifest.json"),
    "coverage": read("analysis/coverage-summary.json"),
    "resources": read("analysis/resources/summary.json"),
    "dependency_path_hints": dependency_hints,
    "assembly": read("analysis/raw/delta-app.asm.manifest.json"),
    "broader_decompilation_manifest_location": "analysis/full-app/",
    "validation_logs": ["analysis/cargo-build.log", "analysis/cargo-test.log",
                        "analysis/cargo-fmt.log", "analysis/pty-verification.log"],
    "limitations": [
        "Decompiler Rust has inferred types, unresolved references and explicit unstructured-jump placeholders.",
        "Only the small crates in recovered/ are authored to compile; they do not implement the full app.",
        "Embedded SQL includes schema alternatives and does not establish the current live schema.",
        "The original app bundle hashes were rechecked when this manifest was written."]}
(ROOT / "analysis/manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
print(json.dumps({"verified_inputs": len(inputs), "main_selected_decompilation": selected}, indent=2))

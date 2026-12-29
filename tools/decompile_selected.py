#!/usr/bin/env python3
"""Reproducible staged native decompilation; output is unverified pseudocode.

The default selects representative named functions across application modules.
Use --limit 0 for every eligible definition. This is still not all native code:
trait glue, closures, dependencies and functions above --max-size are excluded.
"""
import argparse
import collections
import gzip
import hashlib
import json
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[1]
FIRST_PARTY = {"deltadb", "delta_app", "delta_common", "delta_runner", "delta_headless",
               "delta_ipc", "delta_settings", "thread", "worktree_mount", "tools",
               "thread_view", "acp_client", "language_models_cloud", "delta_model_providers",
               "local_turns", "agent", "agent_profiles", "agent_skills"}


def select(limit, max_size):
    groups, seen_names, seen_addresses = collections.defaultdict(list), set(), set()
    source = ROOT / "analysis/inventory/delta-app/functions.jsonl.gz"
    with gzip.open(source, "rt") as stream:
        for line in stream:
            row = json.loads(line)
            name, size = row["demangled"], row["bytes"]
            parts = name.lstrip("<").split("::")
            if (parts[0] not in FIRST_PARTY or "{closure" in name or " as " in name
                    or not size or size > max_size or name in seen_names
                    or row["address"] in seen_addresses):
                continue
            seen_names.add(name)
            seen_addresses.add(row["address"])
            module = parts[0] + "::" + parts[1].split("<")[0].rstrip(">")
            groups[module].append(row)
    priority = re.compile(r"(?:encode|decode|parse|apply|merge|replicate|version|connect|read|write|new|init|open)")
    for rows in groups.values():
        rows.sort(key=lambda row: (not bool(priority.search(row["demangled"])),
                                   row["bytes"], row["demangled"]))
    names = sorted(groups, key=lambda name: (not name.startswith("deltadb::"), name))
    selected = []
    while names and (not limit or len(selected) < limit):
        remaining = []
        for name in names:
            if limit and len(selected) >= limit:
                break
            row = groups[name].pop(0)
            row["recovery_group"] = name
            selected.append(row)
            if groups[name]:
                remaining.append(name)
        names = remaining
    return selected, len(seen_names)


def export(language, selected, args, output):
    target = ROOT / "Delta.app/Contents/MacOS/delta-app"
    command = [str(ROOT / "tools/kuna-v1.906/kuna"), "decompile-all", str(target)]
    for row in selected:
        command += ["--addr", row["address"]]
    command += ["--language", language, "--json", "--jobs", str(args.jobs),
                "--max-fn-seconds", str(args.seconds)]
    (output / (language + ".command.json")).write_text(json.dumps(command, indent=2) + "\n")
    json_path = output / ("selected." + language + ".json")
    with json_path.open("wb") as out, (output / (language + ".log")).open("wb") as log:
        result = subprocess.run(command, stdout=out, stderr=log)
    if result.returncode:
        raise SystemExit(f"Kuna exited {result.returncode}; see {json_path} and {language}.log")
    document = json.loads(json_path.read_text())
    by_address = {int(row["address"], 16): row for row in selected}
    extension = "rs" if language == "rust" else "c"
    directory = output / ("rust-pseudocode" if language == "rust" else "c-pseudocode")
    directory.mkdir(exist_ok=True)
    manifests = []
    for item in document["functions"]:
        row = by_address.get(item["address"])
        if row is None:
            continue
        code = item.get("code") or ""
        folder = directory / row["recovery_group"].replace("::", "/")
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / (f"{item['address']:x}.{extension}")
        prefix = ("// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.\n"
                  f"// Symbol: {row['demangled']}\n"
                  f"// Address: {row['address']}; SHA-256: {row['artifact_sha256']}\n"
                  "// See manifest.json for failures and unresolved control flow.\n\n")
        path.write_text(prefix + code + "\n")
        manifests.append({"address": row["address"], "symbol": row["symbol"],
                          "demangled": row["demangled"], "path": str(path.relative_to(ROOT)),
                          "error": item.get("error"), "has_code": bool(code),
                          "unstructured_goto_placeholders": code.count('panic!("kuna: unstructured goto'),
                          "decompiler_warnings": item.get("warnings"),
                          "code_sha256": hashlib.sha256(code.encode()).hexdigest()})
    summary = {"language": document.get("language"), "selected": len(selected),
               "returned": len(document["functions"]), "run_error": document.get("error"),
               "functions_with_code": sum(row["has_code"] for row in manifests),
               "function_errors": sum(bool(row["error"]) for row in manifests),
               "unstructured_goto_placeholders": sum(row["unstructured_goto_placeholders"] for row in manifests),
               "functions": manifests}
    (directory / "manifest.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({key: value for key, value in summary.items() if key != "functions"}), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--limit", type=int, default=768)
    parser.add_argument("--max-size", type=int, default=4096)
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--seconds", type=int, default=2)
    parser.add_argument("--language", choices=["rust", "c", "both"], default="both")
    args = parser.parse_args()
    selected, eligible = select(args.limit, args.max_size)
    output = ROOT / "analysis/decompiled/delta-app"
    output.mkdir(parents=True, exist_ok=True)
    (output / "selection.json").write_text(json.dumps({
        "policy": "Round-robin by first-party module, named non-closure non-trait definitions, deduplicated by name and entry address",
        "max_function_bytes": args.max_size, "eligible": eligible,
        "selected": len(selected), "whole_application": False,
        "definitions": selected}, indent=2) + "\n")
    print(json.dumps({"selected": len(selected), "eligible": eligible}), flush=True)
    for language in (["rust", "c"] if args.language == "both" else [args.language]):
        export(language, selected, args, output)

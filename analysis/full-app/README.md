# Delta main executable: Rust-language decompiler output

This directory contains **Kuna-generated, unverified Rust pseudocode**, not
Delta's original Rust source or a compilable reimplementation. Native code
does not retain enough information to recover original ownership, types,
macros, build configuration, or source layout. Never execute generated code:
Kuna renders some unresolved jumps as `panic!("kuna: unstructured goto …")`.

Input: `Delta.app/Contents/MacOS/delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
Kuna v1.906 is `tools/kuna-v1.906/kuna`. Exact commands, exit codes,
durations, stderr, and raw JSON are recorded with each batch under
`batches/`; `selection.json` gives the requested addresses and source
symbols. `manifest.json` gives returned counts, exact raw hashes, integrity
checks, output groups, and omissions. `function_index.jsonl` maps each
function's binary address to both its raw JSON byte range and grouped
`rust-pseudocode/<crate>/part-*.rs` location. Errors are also listed in
`function_errors.jsonl`; `omissions.jsonl` lists every discovered entry not
returned by the completed batches.

All 27 batches completed and returned the requested 6,689 function records.
The final grouped output has 6,688 bodies and one function-level error.
The baseline had five two-second watchdog errors. A targeted eight-second
retry recovered four bodies; the fifth, `0x1010cffe4`, still timed out at
eight seconds and in a separate 30-second serial attempt. Their original
errors remain in the baseline JSON. `initial_function_errors.jsonl` records
all five, while `function_errors.jsonl` records the one still unresolved.
`function_index.jsonl` identifies the effective source record and baseline
record separately for each recovered function. The exact retry commands,
raw JSON, stderr, and exit statuses are in `retry-timeouts*` and indexed by
`manifest.json` under `retry_documents` and `retry_attempts`.

The Rust renderer emitted 21,593 unresolved-jump `panic!` placeholders in
the final bodies. These are explicit gaps in translation, even for functions
that otherwise have code. See `manifest.json` for the exact counts and
machine-checked input/output integrity fields.

The selected cohort is every named first-party direct definition in the
symbol inventory at or below 4,096 bytes, after deduplicating names and
addresses. It excludes trait implementations, closures, dependencies, and
larger functions. This selection has 6,689 addresses. The grouping by
demangled crate is heuristic, particularly for monomorphized code. Reproduce
the resumable 256-address export and postprocessing with:

```sh
python3 tools/decompile_all.py --cohort first-party --max-size 4096 --jobs 4 --seconds 2 --batch-size 256
```

Existing batch statuses are preserved and skipped. To rebuild grouped files
and manifests from completed batches without running the decompiler, use the
same command with `--process-only`. Each output is generated from the exact
command in its `batch-*.status.json`; per-function errors and placeholders
remain in the raw JSON and generated files.

Two earlier full-image experiments are preserved for audit. The unrestricted
run targeted 205,112 CODE-backed functions with four workers, one second per
function and structure synthesis off. After 135 seconds it had logged 140
functions, and its early result chunk contains one-second budget errors. The
4,096-byte limited run targeted 201,757 functions; after 126 seconds its
workers had produced partial binary chunks but no completed merged JSON.
Both were stopped because a single finish-only JSON would take too long to
produce a reviewable artifact. Their stderr, zero-byte raw output, and
worker snapshots are named `kuna-rust-all.*`, `kuna-rust-max4096.*`, and
`aborted-*-job-snapshot/`. Worker processes changed during the unrestricted
run; the reason for each restart was not established.

An initial 6,689-address single invocation was also stopped before worker
startup. The saved `first-party-parent-sample.txt` showed 741 of 742 sampled
stacks in repeated address resolution, including
`function_entries_canonical`; batching permits completed raw JSON to be
retained incrementally. Kuna's own stderr notes that parallel processing
can differ from a serial callee-first run in inferred call argument and
array types. These are decompiler-inference limits, not claims about the
Delta application's runtime behavior.

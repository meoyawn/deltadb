# Large first-party function decompilation

This directory preserves Kuna 1.906's Rust **pseudocode** for the 229 named,
first-party `delta-app` function definitions larger than 4,096 binary bytes in
[`large-function-priorities.jsonl`](../large-function-priorities.jsonl). These
renderings are neither original source nor necessarily compilable Rust. In
particular, Kuna represents unsupported unstructured branches with `panic!`
placeholders; their count is recorded per function and in the manifests.

The baseline used `decompile-all --language rust --jobs 2
--max-fn-seconds 2 --option structsynth off`, in batches of at most 64 entry
addresses. Its complete per-batch responses, stderr, executable arguments,
binary digest, and per-address errors are retained in [`batches/`](batches/)
and [`manifest.json`](manifest.json). A later `retry-8s/` pass retries each
baseline watchdog timeout once with eight seconds per function. It preserves
the original errors, raw responses, and a separate manifest.

The baseline produced 106 bodies and 123 two-second watchdog errors. The
eight-second pass recovered 72 more bodies from all 123 errors. The
[`combined-manifest.json`](combined-manifest.json) indexes the best available
`.rs` file for every address: 178 bodies, 51 unresolved timeouts. It retains
both baseline and retry errors and file paths so the chosen body can be traced
to its raw response. The 178 selected renderings contain 7,737 explicit Kuna
unstructured-goto `panic!` placeholders.

Generated `rust-pseudocode/*.rs` files identify the binary SHA-256, entry
address, and original symbol. Addresses are selected directly from the local
Mach-O symbol table; inferred crate names and source file references in the
input are provenance clues, not access to Delta's original source files.

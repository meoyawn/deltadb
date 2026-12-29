# Delta CLI binary analysis

Target: `../../Delta.app/Contents/MacOS/delta` (arm64 Mach-O, 12 MiB).
SHA-256: `810703cdb0a417f60071e631f9f5338212c4535a05872a4d0c285e4b7e56fcf3`.

REA evidence:

- `macho.json`: `ev_3ce2c100d493b9aa0977d44305fad1f9fbb27246ef10f9f1d6f25c8f67f98e9b`
- `rust.json`: `ev_6843ebb27efbc5aa9fa9f104b95e70e16cb8a69c0cc022baf270cde68a5d326c`
- `read-record-batch-rea.json`: `ev_d389557d4bc91ae117396f5f3e6ef7f4d0b55f627dce1a499d64335c40d4036f`

The symbols inventory is `symbols.tsv`. It includes all 19,471 address-bearing
`nm` rows, paired with Rust-demangled names. Among them, 25 entries start with
`delta::`, the CLI's own crate. Symbols also show shared crates including
`deltadb`, `delta_ipc`, `gpui`, and `delta_app`; symbol presence alone does not
establish that a path executes in every invocation.
The binary also contains the build-time source path
`crates/delta/src/delta_cli.rs`. This is a path string, not the source file.
Kuna's separate whole-image discovery inventory is `discovered-functions.json`:
14,682 callable entries, SHA-256
`b2f92d1eb31d645fa2d52cce7014087a46d9106e21e51847c68111a16b3d279f`.

`c-selected.json` and `rust-selected.json` are Kuna v1.906 batch decompilations
of those 25 `delta::` functions, selected by their symbol-backed addresses.
Both report 25 functions without a per-function error. The Rust rendering has
424 explicit `panic!("kuna: unstructured goto...")` placeholders across the
batch. They represent missing branch translations, not executable behavior in
the shipped CLI. Its one-function versions are under `rust-pseudocode/`.
Readable per-function C excerpts are in `c-pseudocode/`.
Use the C output to follow branches, and the original binary and addresses to
verify significant claims. Neither renderer recovers the original Rust source.

Observed call chain: `delta::connect_or_start_app` at `0x100018394` connects to
a Unix socket and may spawn the app. `delta::exchange_request` at
`0x100017548` calls `delta_ipc::Connection::{send,receive}` with
`IpcHandshake`, `IpcHandshakeResponse`, `IpcRequest`, and `IpcResponse`.
This supports describing the CLI as an IPC frontend for the desktop app.

The hand-written, compiling Rust subset is in `../../recovered/delta-cli/`.
It reconstructs `current_thread_id` and `read_record_batch` with explicit
limits. Its README names inferred interfaces and remaining unknowns.

The attempted broad REA `analyze_function` export was cancelled after its
discovery inventory was copied. The entire 14,682-function C/ASM export did
not finish. `main.json` records REA's `capability_unavailable` result with
`kuna:decompile-project` interrupted by SIGINT. REA exited with status 1,
removed its staging build, and had no owned child process remaining. The
25-function selected batch and focused REA Evidence above completed separately.

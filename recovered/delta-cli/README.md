# Delta CLI: reconstructed Rust subset

This crate is a hand translation of two identifiable functions in the supplied
`Delta.app/Contents/MacOS/delta` ARM64 binary. It is **not** original source,
an application clone, or a drop-in CLI replacement.

- `current_thread_id`: `delta::current_thread_id` at `0x100017e0c`, observed
  `std::env::var("DELTA_CURRENT_THREAD_ID")` with errors mapped to absence.
- `read_record_batch`: `delta::read_record_batch::<StdinLock>` at
  `0x100014af4`, observed newline collection, UTF-8 conversion, a 256-record
  bound, a 16 MiB input-record bound, a 16 MiB estimated batch budget, and raw
  control-character rejection. The estimate is `sum(2 * record_len + 3)`.

Kuna's C output supporting these observations is in
`../../analysis/cli/current_thread_id.c` and
`../../analysis/cli/read_record_batch.c`; the complete REA artifact metadata is
`../../analysis/cli/macho.json` and `../../analysis/cli/rust.json`.

The high-level function signature, error type, exact buffer-read timing and
behavior at the 16 MiB batch boundary were inferred. These may differ from
the compiled CLI. Kuna's Rust renderer produces unsafe pseudocode and may
insert `panic!("kuna: unstructured goto")` in place of branches, so its output
in `../../analysis/cli/rust-pseudocode/` is reference material only.

Build with `cargo check --manifest-path recovered/delta-cli/Cargo.toml`.
The workspace's `.cargo/config.toml` enables `kache` as the compiler wrapper.

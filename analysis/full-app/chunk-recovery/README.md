# Kuna worker-chunk recovery

The two aborted `delta-app` export attempts left incremental Kuna v1.906
`KUNAJOBRES07` worker result streams. The recovery script reads those existing
files; it does not run the app or invoke the decompiler. The target Mach-O
SHA-256 is `50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.

## Recovered material

- **938 complete result frames** at 938 unique addresses, of which **676 contain
  complete emitted Rust pseudocode**. The other **262** contain Kuna's
  `per-function decompile budget exceeded (1 s)` error and no code.
- In `aborted-all-job-snapshot`, two nonempty streams yielded 163 frames: 6
  code, 157 errors. Its other two `.res` files are zero bytes and contain no
  stream magic or recoverable frame.
- In `aborted-max4096-job-snapshot`, four streams yielded 775 frames: 670
  code, 105 errors.
- Every nonempty `.res` ends at a complete frame boundary. There were no
  truncated tails, malformed frames, or duplicate addresses among the saved
  chunks. These statements apply only to the **files saved in the snapshots**;
  they do not imply the whole export finished.

`records.jsonl.gz` stores every decoded field of each complete `FuncResult`,
including `code`, `error`, the producer's symbol name, function metadata,
original stream path, byte offset, frame length, and frame SHA-256. The linked
`functions.jsonl.gz` symbol inventory supplies demangled names where available.
`index.jsonl` is a smaller searchable list with code byte lengths and SHA-256
digests. `manifest.json` gives per-stream counts, source hashes, and explicit
empty-file/tail status. One recovered code frame at `0x10587b2f8` has no matching
symbol-inventory row; its producer name `sub_10587b2f8` is retained without a
fabricated demangling.

The six files in `pseudocode/` materialize all 676 code bodies as `.rs` text,
grouped by the original snapshot and chunk. Every block begins with its
address, original stream frame offset and length, frame SHA-256, and demangled
name. These annotations separate the functions; the exact emitted code string
for each is also preserved in `records.jsonl.gz` with its code SHA-256 in
`index.jsonl`.

The parser follows the exact v1.906 frame writer/decoder in
[`jobs/wire.rs`](https://github.com/Noelo-Lab/kuna/blob/v1.906/decompiler/crates/kuna-cli/src/jobs/wire.rs)
and its nested `FunctionRecord` layout in
[`kuna_structsynth/shard.rs`](https://github.com/Noelo-Lab/kuna/blob/v1.906/decompiler/crates/kuna-decomp/src/p5_types/kuna_structsynth/shard.rs).
Local copies and their Git blob hashes are recorded in
`upstream-provenance.json`. Every frame was parsed through its final metadata
field, required to consume its declared body length exactly, and checked
against the matching chunk `.spec` address. A separate integrity pass checked
all 938 archived frame and code digests against the saved `.res` files.

Run `python3 tools/recover_kuna_chunks.py` from the repository to regenerate
the archive, or add `--summary-only` to validate without writing. To print one
body, run for example:

```sh
python3 tools/recover_kuna_chunks.py --extract 0x1057acbe4
```

Kuna's Rust output is decompiler pseudocode: it may use invented types,
unstructured control flow, or invalid Rust. It is byte-for-byte recovered
*emitted text*, not original source and not a claim that these functions compile.

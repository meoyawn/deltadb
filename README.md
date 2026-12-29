# Delta.app recovery workspace

This directory contains binary-derived Rust pseudocode, native evidence, and
compiling Rust reconstructions of DeltaDB mechanisms. Start with
[the recovered core](recovered/deltadb-core/README.md) and
[the design recovery requirements](design/README.md). This is an ongoing
reconstruction, not Delta's original source tree or a replacement desktop app.

Retained Rust output covers **7,488 distinct main-executable addresses**.
Within the two selected named-definition cohorts, 6,866 of 6,918 addresses have
pseudocode bodies and 52 still report analysis timeouts. Dependency code,
closures and other unselected entries remain listed in the omission inventory.

The supplied bundle is Delta 0.1.0 (`com.zed-industries.delta`), with three
arm64 Mach-O executables. The main app and CLI retain Rust symbols. The small
PTY helper has C-style symbols and libc calls; its original language is not
established conclusively.

## Read the recovered code

| Result | Location | Coverage |
| --- | --- | --- |
| DeltaDB core mechanisms in compiling Rust | [deltadb-core](recovered/deltadb-core/README.md) | Causal IDs/codecs, history frontiers, text fragments, storage writes, checkpoints, replica cursors, file ownership and client state; incomplete at documented boundaries |
| Broad first-party Rust recovery | [analysis/full-app](analysis/full-app/README.md) | 6,688 bodies from 6,689 selected addresses across 18 crate groups; one unresolved analysis timeout |
| Larger application functions | [large-function recovery](analysis/large-functions/README.md) | 178 bodies from 229 addresses after retries; 51 unresolved timeouts |
| Selected main-app Rust | [rust-pseudocode](analysis/decompiled/delta-app/rust-pseudocode/) | 768 named functions across app and DeltaDB modules; 1,498 unresolved-jump placeholders |
| Matching C pseudocode | [c-pseudocode](analysis/decompiled/delta-app/c-pseudocode/) | Same 768 addresses, for checking branch structure |
| CLI Rust pseudocode | [CLI analysis](analysis/cli/README.md) | All 25 surviving `delta::` definitions; 424 unresolved-jump placeholders |
| Helper decompilation | [helper export](analysis/decompiled/delta-pty-helper/README.md) | All 16 discovered entries, including imported stubs |
| Recovered interrupted output | [chunk recovery](analysis/full-app/chunk-recovery/README.md) | 676 complete Rust bodies and 262 preserved budget errors from interrupted jobs |
| Compiling Rust helper | [delta-pty-helper](recovered/delta-pty-helper/README.md) | PTY creation, descriptor transfer, framing, parsing, and exec |
| Compiling CLI subset | [delta-cli](recovered/delta-cli/README.md) | Thread-ID environment lookup and bounded record reading |
| Compiling DeltaDB subset | [deltadb-primitives](recovered/deltadb-primitives/README.md) | Git config boolean parsing and link-varint decoding/encoding |

Decompiler-inserted `panic!("kuna: unstructured goto...")` calls mark branches
that the Rust renderer did not translate. They are not panic behavior observed
in Delta. Raw decompiler output also has inferred types and unresolved globals
and calls; it is deliberately outside the Cargo workspace.
The broad pass retains 21,593 such unresolved-jump placeholders. Its
[function index](analysis/full-app/function_index.jsonl) maps names and original
addresses to the generated Rust file and line, plus exact raw JSON ranges.
The [large-function combined index](analysis/large-functions/combined-manifest.json)
selects the best available file from its baseline and retry passes.

The hand-translated crates document their original addresses, observed control
flow, inferred Rust interfaces, and remaining limits. Compilation verifies
those translations as Rust; it does not establish full app compatibility.

## Build and verify the translations

The project-local [.cargo/config.toml](.cargo/config.toml) uses the installed
`kache` compiler wrapper. It does not change global Cargo configuration.

```sh
cargo build --workspace --offline
cargo test --workspace --offline
cargo fmt --all --check
python3 recovered/delta-pty-helper/verify.py
python3 tools/native_oracle_compare.py
python3 tools/build_design_map.py
```

The helper comparison launches only the supplied PTY helper and its Rust
translation, using local socketpairs and a controlled child command. It checks
five observable protocol scenarios. The core has address-backed behavior tests
and comparisons with original machine code for selected pure functions. See
[the oracle report](analysis/design/oracle/REPORT.md) for exact cases and limits;
the comparison command consumes recorded native results and builds the Rust
through kache. The GUI and its cloud services were not launched.
Validation logs and subsystem reports are under [analysis](analysis/).

## Evidence and recovered structure

- [INVESTIGATION.md](analysis/INVESTIGATION.md) separates binary observations,
  documentation claims, and remaining reconstruction work.
- [Main function inventory](analysis/inventory/delta-app/summary.json) describes
  225,651 symbol-backed function records at 204,493 distinct addresses. Aliases
  and duplicated instantiations make record counts larger than address counts.
  `functions.jsonl.gz` retains names, demangled names, linker lengths, object
  hints, file offsets, and the input hash. `source-paths.txt` lists 686 embedded
  crate source-path references; it does not contain those source files.
- [SQL/data model recovery](analysis/resources/DATA_MODEL.md) links 79 unique
  byte-exact table/index statements from 141 occurrences, including storage,
  timeline, checkpoint and replication structures. Every statement was checked
  in SQLite. Multiple schema versions coexist in the executable.
- [REA Evidence](analysis/rea/) records Mach-O identity, Rust metadata and native
  pseudocode. REA 6.7.0 was built from the user-selected checkout at
  `/Users/meoyawn/Developer/github/rea`.
- [Dependency path hints](analysis/dependency-hints/delta-app.json) retain 301
  crate/version directory pairs from the main executable and their byte
  locations. They are embedded path observations, not authenticated package
  versions, dependency edges, or a recovered `Cargo.lock`.
- [Full native assembly](analysis/raw/delta-app.asm.gz) preserves `otool -tvV`
  output for the main executable: approximately 1.25 GB uncompressed.
  [Its manifest](analysis/raw/delta-app.asm.manifest.json) identifies the producer
  and compressed file digest.
- [Larger-function index](analysis/large-function-priorities.jsonl) identifies
  named definitions above 4,096 machine-code bytes, with original addresses
  and linker lengths. It provides concrete follow-up targets where code is
  still unresolved.

Kuna 1.906 was acquired from its official release and checked against the
GitHub release asset SHA-256. Its [provenance](tools/kuna-v1.906/provenance.json)
and licenses are saved locally. REA's adapter identifies this release as newer
than its verified 1.833 reference; this limitation is retained in its Evidence.

## Reproduce selected analysis

```sh
cargo build --release --offline -p delta-symbol-demangle
python3 tools/recover_inventory.py
python3 tools/extract_resources.py
python3 tools/extract_dependency_hints.py
python3 tools/decompile_selected.py
```

The inventory utility uses the workspace's release demangler. The decompiler
driver records its exact argument vector and selection, emits both Rust and C, and preserves
per-function errors and placeholder counts. Its default is a representative
selection, not all native code.

Original source recovery remains limited by optimization and missing source
and debug information. Source names survive, but comments, macros, lifetimes,
many types, inlined boundaries, and discarded code cannot be recovered simply
by decompiling this bundle.

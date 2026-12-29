# DeltaDB core recovery

This crate is being recovered from the supplied arm64 executable. Its purpose is
to make DeltaDB's actual mechanisms explicit in Rust, with original-code evidence
and meaningful independent validation. It must not silently substitute a simpler
compatible database design.

Target SHA-256: `50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
Subsystem evidence and unresolved obligations are under `analysis/design/` and
`design/README.md`. The crate is intentionally incomplete while recovery proceeds.

| Rust module | Implemented mechanism | Native evidence and limits |
| --- | --- | --- |
| [causal.rs](src/causal.rs) | Actor/delta identities, clocks, sorted batch frontier and causal parent selection | [causal report](../../analysis/design/causal/REPORT.md) |
| [codec.rs](src/codec.rs) | Nested versioned MessagePack IDs/frontiers and unknown-field skipping | [causal report](../../analysis/design/causal/REPORT.md) |
| [collections.rs](src/collections.rs) | COW bitmap hash-trie insertion, spill/split and collision rules, bounded B-tree append | [collections report](../../analysis/design/collections/REPORT.md) |
| [history.rs](src/history.rs) | Batch-parent reachability, timeline origin/dependency validation, reset and common-ancestor recovery | [history report](../../analysis/design/history/REPORT.md) |
| [text.rs](src/text.rs) | Insertion/fragment identity, tombstones, split/projection, span coalescing and alias clipping | [text report](../../analysis/design/text/REPORT.md) |
| [storage.rs](src/storage.rs) | Exact SQLite node/root writes, overflow chunks, reference-count transitions and rollback | [storage report](../../analysis/design/storage/REPORT.md) |
| [sqlite.rs](src/sqlite.rs) | Real SQLite execution binding and overflow/refcount/rollback integration check | [storage report](../../analysis/design/storage/REPORT.md) |
| [schema.rs](src/schema.rs) | Registry lookup, first-registration rule and ClientState's compressed envelope | [schema report](../../analysis/design/schema/REPORT.md) |
| [checkpoint.rs](src/checkpoint.rs) | Framing, publication CAS, evolution scheduling and stale-builder guards | [checkpoint report](../../analysis/design/checkpoint/REPORT.md) |
| [replication.rs](src/replication.rs) | Generation/sequence guards, partial pack codec and validated outbox counters | [replication report](../../analysis/design/replication/REPORT.md) |
| [filesystem.rs](src/filesystem.rs) | Inode wire identity, competing path ownership, Unicode collision and line endings | [filesystem report](../../analysis/design/filesystem/REPORT.md) |
| [client.rs](src/client.rs) | Schema stamp before edit IDs, wake generation and reload-flag lifecycle | [client report](../../analysis/design/client/REPORT.md) |

Deeper object/merge/replication/checkpoint and collection paths are being
recovered. A module's presence does not mean the whole subsystem is
implemented. Several functions express a proven state transition using inputs
already loaded or validated by an unrecovered caller; each such boundary is
documented in its Rust interface and report. There is no complete database
engine or end-to-end compatibility claim.

Rust builds use the workspace's `kache` configuration. Generated decompiler Rust
is retained as evidence outside this crate; handwritten translations require a
source map to original code and justified behavior checks.

```sh
cargo test --offline -p deltadb-core-recovered
python3 tools/native_oracle_compare.py
python3 tools/build_design_map.py
```

[The source map](../../design/source-map.json) binds address annotations to
original function-byte hashes, instruction owners, data addresses and retained
C/assembly/Rust pseudocode. It verifies provenance, not semantic equivalence.
[The independent audit](../../analysis/design/audit/REPORT.md) records concrete
translation errors found and corrected. Original-code execution is limited to
the paths and ABIs documented in [the oracle report](../../analysis/design/oracle/REPORT.md).

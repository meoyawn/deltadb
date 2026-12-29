# Checkpoint, snapshot evolution, and archive evidence

Target: `Delta.app/Contents/MacOS/delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
The recovered executable Rust slice is
[`recovered/deltadb-core/src/checkpoint.rs`](../../../recovered/deltadb-core/src/checkpoint.rs).
It models observed framing, a byte-level manifest view, selected nested
records, an install-state projection, and durable scheduling transitions. It
is not yet a full checkpoint encoder, snapshot evolution algorithm, or archive
retention implementation.

## Mechanisms now represented in Rust

| Behavior | Native witness | Raw / focused rendering | Rust |
| --- | --- | --- | --- |
| Checkpoint frame dispatch, eight-byte magic and big-endian version 1 | `0x10617ccc0`, especially `0x10617cce8..0x10617cd40` | [`query03/10617ccc0.assembly.json`](query03/10617ccc0.assembly.json), [`C pseudocode`](../../decompiled/delta-app/c-pseudocode/deltadb/history_checkpoint/10617ccc0.c) | `parse_checkpoint_frame` |
| Cached checkpoint base is MessagePack array `[UUID bin16, DeltaId, HistoryVersion]` | `0x10616b5f4`, `0x10616b1dc`, UUID leaf `0x105e0367c` | [`encoder`](query01/10616b5f4.c), [`UUID leaf`](query08/105e0367c.c), [`decoder`](query01/10616b1dc.c) | `encode_cached_checkpoint_base`, `decode_cached_checkpoint_base` |
| Checkpoint manifest requires four collections, then u32 and three optional collections, and skips surplus fields | `0x10617ccc0`, u32 decoder `0x105dad830` | [`top-level decoder`](../../decompiled/delta-app/c-pseudocode/deltadb/history_checkpoint/10617ccc0.c), [`u32 decoder`](query12/105dad830.c) | `inspect_history_checkpoint_manifest` |
| Register/map records carry ID, one/two binary values, and DeltaId; object refs carry ID and a 20-byte bin OID | `0x106158ae0`, `0x1061597d8`, `0x106159d20`, `0x106159fdc`, `0x105dcd4ac` | [`register`](query12/106158ae0.c), [`map`](query12/1061597d8.c), [`register ref`](query12/106159d20.c), [`map ref`](query12/106159fdc.c), [`OID decoder`](query15/105dcd4ac.c) | `inspect_checkpoint_registers`, `inspect_checkpoint_map_entries`, `inspect_checkpoint_register_object_refs`, `inspect_checkpoint_map_object_refs` |
| Scratch refs carry ID, bin20 OID, fragment index and optional boolean; worktrees begin with DeltaId, LocalRepositoryId, WorktreeHead, then file entries, inodes and repository version | `0x106159304`, `0x10615d8ec` | [`scratch ref`](query12/106159304.c), [`worktree`](query17/10615d8ec.c) | `inspect_checkpoint_scratch_buffer_refs`, `inspect_checkpoint_worktrees` |
| Direct object OIDs from scratch, register and map references are sorted and deduplicated; two native worktree-file variants also carry OIDs | `0x106185010`, `0x10618517c..0x1061851a0` | [`object traversal`](query01/106185010.c), [`assembly`](query18/106185010.assembly.json) | `direct_checkpoint_object_oids`, `worktree_file_native_variant_references_oid` |
| Snapshot install validates candidate frontier before insertion; DAG install updates timestamp, conditionally stages epoch, marks dirty, and caches incoming frontier | `0x105d6844c`, `0x1062929ec` | [`StoredHistory`](query09/105d6844c.c), [`HistoryDag`](query11/1062929ec.c), [`DAG assembly`](query10/1062929ec.assembly.json) | `validate_checkpoint_snapshot_version`, `DagCheckpointProjection::install_frontier` |
| Publication phase admits only discriminants 0–5 | `0x1062f694c` | [`C pseudocode`](../../decompiled/delta-app/c-pseudocode/deltadb/checkpoint_publication/1062f694c.c) | `CheckpointPublicationPhase::from_sql` |
| Conditional publication phase update and returned match | `0x105eaa858`; SQL `0x1091fa0a3` | [`C pseudocode`](query02/105eaa858.c), [`exact SQL`](sql/transition_publication_phase.sql) | `transition_publication_phase` |
| Timeline target upsert retains active evolution UUID | `0x105eac378`; SQL `0x1091e36d6` | [`C pseudocode`](query02/105eac378.c), [`exact SQL`](sql/record_timeline_target.sql) | `TimelineEvolutionStates::record_target` |
| Attach requires target version match and active UUID null or equal | `0x105e9e548`; SQL `0x1091e321d` | [`C pseudocode`](query02/105e9e548.c), [`exact SQL`](sql/attach_timeline_evolution.sql) | `TimelineEvolutionStates::attach` |
| Finish clears all rows for `(history_key, evolution_uuid)` | `0x105e9f09c`; SQL `0x1091e33c1` | [`C pseudocode`](query02/105e9f09c.c), [`exact SQL`](sql/finish_timeline_evolution.sql) | `TimelineEvolutionStates::finish` |
| Choose active evolution by minimum work order | `0x105e96d54`; SQL `0x1091f8224` | [`C pseudocode`](query02/105e96d54.c), [`exact SQL`](sql/next_timeline_evolution.sql) | `TimelineEvolutionStates::next_active` |
| Builder records observed and dirty sequences monotonically | `0x105eb3644`; SQL `0x1091e3a0c`, `0x1091e3be0` | [`C pseudocode`](query05/105eb3644.c), [`state SQL`](sql/record_builder_state.sql), [`work SQL`](sql/record_builder_work.sql) | `CheckpointBuilderQueue::record_update` |
| Builder picks least work order and guards stale completion | `0x105eb09e4`, `0x105eb3e88`; SQL `0x1091fb240`, `0x1091e3dae`, `0x1091e3ebb` | [`C pseudocode`](query04/105eb3e88.c), [`next SQL`](sql/next_builder_work.sql), [`delete SQL`](sql/finish_builder_delete_work.sql), [`settle SQL`](sql/finish_builder_settle_state.sql) | `next_work`, `delete_work_if_unchanged`, `settle_if_observed` |
| Requeue from currently observed sequence after guarded work deletion | `0x105eb1574`; SQL `0x1091fb34b`, `0x1091fb444` | [`C pseudocode`](query05/105eb1574.c), [`requeue SQL`](sql/finish_builder_work_requeue.sql) | `requeue_from_observed` |
| Archive prune eligibility uses a descending sequence retention offset, then chooses the oldest cursor-bearing pack | `0x105eae194`; SQL `0x1091fa8c8` | [`C pseudocode`](query05/105eae194.c), [`exact SQL`](sql/next_archived_pack_to_prune.sql) | `ArchivedPackPruneQueue::next_eligible` |
| Archive prune cursor compares stored ranges and old cursor; completion clears cursor | `0x105eae194`; SQL `0x1091fadf3`, `0x1091fb186` | [`cursor SQL`](sql/prune_pack_cursor_cas.sql), [`completion SQL`](sql/prune_pack_metadata_delete.sql) | `compare_and_set_cursor`, `mark_fully_pruned` |

The SQL copies are exact byte ranges of the target's `__const` section; each
file offset, virtual address, byte count and SHA-256 is in
[`sql/manifest.json`](sql/manifest.json). The extraction script verifies the
original binary hash before writing and checks existing SQL for changes. The
recovered SQLite schema used for validation is under
[`analysis/resources/sql`](../../resources/sql), including the publication,
timeline evolution, evolution work, builder state, and builder work tables.

## What the evidence establishes

The header branch at `0x10617ccec` compares the first byte to `0x44` (`D`).
Non-`D` input goes to the legacy MessagePack path. A `D` prefix checks eight
bytes against the little-endian immediate for `DLTACKPT`, then requires twelve
bytes and compares the raw version word to `0x01000000`. The `rev` instruction
at `0x10617cd30` confirms the serialized four-byte version is big-endian `1`.
The subsequent MessagePack field decoder is much larger and is **not** covered
by the frame parser.

The top-level checkpoint manifest decoder reads a MessagePack array. Its first
four elements are vectors of `HistoryCheckpointRegister`,
`HistoryCheckpointMapEntry`, `HistoryCheckpointScratchBufferRef`, and
`HistoryCheckpointWorktree`; all four are required. An older four-element
record defaults field 5 (`u32`) to zero and fields 6–8 to absent. Field 6 is
`Option<Vec<MapId>>`, field 7 is
`Option<Vec<HistoryCheckpointRegisterObjectRef>>`, and field 8 is
`Option<Vec<HistoryCheckpointMapObjectRef>>`. Extra fields are consumed and
ignored. The primitive `u32` decoder accepts positive signed MessagePack
markers as well as unsigned ones. The Rust manifest view preserves collection
wire bytes and validates only their outer array shape. It does **not** validate
their nested records, the checkpoint hash, or trailing data.

The register record decoder requires three elements: `RegisterId`, binary
`Bytes`, and `DeltaId`. The map entry requires four: `MapId`, two binary
`Bytes` values, and `DeltaId`. Both skip later fields. Register and map object
references require two elements: their respective ID and a 20-byte binary
OID. The called primitive at `0x105dcd4ac` rejects any other declared OID
length. `RegisterId` and `MapId` each dispatch on a two-variant enum: variant
0 holds a `DeltaId`, variant 1 a `FieldId` (`0x105d3d3b4`, `0x105d3c000`,
[`query15`](query15), [`enum reader`](query16/105d8d314.c)). The canonical
ID decoder in `delta.rs` handles both variants and is used by these views.
This makes IDs, binary values and OIDs usable without falsely claiming a
complete checkpoint decoder.

Scratch buffer references have a `ScratchBufferId`, 20-byte OID, and
`FragmentIndexSnapshot<DeltaId>`; a fourth boolean defaults to false if
absent or nil. A worktree record requires its first three fields: `DeltaId`,
`LocalRepositoryId`, and `WorktreeHead`. Subsequent fields are a vector of
`FileTreeEntry<DeltaId>`, a vector of `HistoryCheckpointInode`, and a
`RepositoryVersion`. Later slots include retired fields and optional merge
conflicts and `HistoryVersion`. The Rust views decode the object IDs, DeltaId,
and simple OID/boolean values, preserve the complex nested values as raw
MessagePack, and consume later fields. They cannot install file trees or
validate the retained nested values.

The native `object_oids` traversal starts with scratch-buffer reference OIDs,
then register and map object-reference OIDs, and finally selected worktree
file OIDs. It sorts and deduplicates the resulting 20-byte hashes. Rust
implements the three direct collections and their sort/dedup. The native
worktree-file branch tests the first native u64 discriminant and selects only
`0x8000000000000000` and `0x8000000000000001`; it then reads a 20-byte OID
at native offset `0x160`. This predicate is in Rust, but the worktree file
records are not decoded from the manifest yet. The collection function is
therefore explicitly named `direct_checkpoint_object_oids` and does not claim
to enumerate the full checkpoint object graph.

`CachedCheckpointBase` has a separate three-field MessagePack encoding; it
is not the whole checkpoint manifest. Its UUID is always `c4 10` followed by
16 bytes in the original encoder. The DeltaId and HistoryVersion fields use
the canonical causal codec in `causal.rs` and `codec.rs`. The decoder accepts
surplus fields and normalizes decoded frontier IDs through
`HistoryVersion::from_ids`.

`StoredHistory::install_checkpoint_snapshot` compares the incoming snapshot's
entire frontier with the requested frontier **before** initializing recent
versions, inserting the snapshot, or invoking the DAG installer. The DAG
installer compares the incoming frontier to its prior latest frontier; its
boolean result and `stage_epoch` call depend on that equality. It updates the
maximum timestamp from the last frontier ID, or zero for an empty frontier.
When the tracked timeline has no materialization, it creates one from the
incoming frontier. An existing materialization invokes a storage-backend
decision that either retains it or replaces it; the Rust projection requires
that decision explicitly. Both paths mark the timeline dirty and insert the
new latest frontier into the cache. `StoredHistory` then prunes older snapshots
only if they have neither a non-evolution pin nor a version-keyed pin. Its
retention selection and snapshot payload installation are not in the Rust
projection.

The publication phase transition query is `UPDATE ... SET phase=?,
updated_at_ms=? WHERE publication_uuid=? AND phase=? RETURNING
publication_uuid`. This is a compare-and-swap on the old phase. Its SQL does
not require the new phase to be adjacent. The schema constrains `phase IN
(0,1,2,3,4,5)` and `updated_at_ms >= created_at_ms`; the native method checks
for a negative proposed update time before issuing SQL. No semantic names for
the six phase integers have been recovered.

The timeline evolution state has a separate target version key and active
evolution UUID. Updating the target version does not clear the active UUID.
Attachment requires the stored target to equal the requested target and an
active UUID that is null or already the same UUID. Completion clears all
matches across a history. Work order is `INTEGER PRIMARY KEY AUTOINCREMENT`
with unique evolution UUID; the selection query groups active rows by UUID and
orders by `MIN(work_order)`. These exact guards are in Rust; the operation
payload and snapshot transformation are still unknown.

The checkpoint builder's two upserts both apply SQL `MAX`, one to
`observed_through_sequence`, one to `last_dirtied_by_sequence`. The ordered
work row is therefore not erased by a stale evaluation: the delete query
matches its work order, timeline and dirty sequence. A separate update to the
builder state matches `observed_through_sequence` before writing the desired
settled sequence. Rust exposes the two operations separately because the
surrounding transaction's commit and rollback behavior has not yet been
traced. The table has a nonnegative sequence CHECK and a unique timeline key.

The archive-prune candidate query at `0x1091fa8c8` computes its retention
boundary from *all* pack sequences for one history and generation, with
`ORDER BY sequence DESC LIMIT 1 OFFSET ?`. It then chooses the oldest pack
with a positive batch count and nonnull prune cursor no newer than that
boundary. The cursor update at `0x1091fadf3` compares both `delta_ranges` and
the old cursor in its `WHERE` clause. Since it uses `delta_ranges = ?`, a null
stored value never satisfies that comparison, even with a null parameter.
`ArchivedPackPruneQueue` is a projection of rows already valid under the
table's primary key and CHECK constraints; it does not decode ranges or delete
payloads.

## Other observed checkpoint and retention paths, not implemented yet

- `HistoryCheckpoint::object_oids` at `0x106185010` also follows selected
  worktree-file variants. The native-memory discriminant predicate is
  recovered, but traversal from serialized worktree records is not; the Rust
  direct-OID function is only a subset of the native object graph. Raw C:
  [`query01/106185010.c`](query01/106185010.c).
- The codec for `CheckpointReplayHistory` writes
  an eight-element array at `0x10615ac2c`, and `CheckpointReplayProgress`
  writes a seven-element array at `0x10615ba04`; neither is yet a complete
  independently checked codec. Raw C is in [`query01`](query01).
- `history_checkpoint_proof_covers_delta_id` at `0x105eaacd4` queries both
  `history_checkpoint_satisfied_delta_ids` and
  `history_checkpoint_satisfied_versions`, unioning them before `LIMIT 1`.
  The version fallback uses `INSTR(',' || version || ',', ?) > 0`. The exact
  version-token construction and proof persistence require further tracing.
  See [`proof SQL`](sql/proof_covers_delta.sql) and
  [`C pseudocode`](query04/105eaacd4.c).
- `prune_archived_history_delta_batches` at `0x105ea6970` and
  `prune_next_archived_history_replication_pack` at `0x105eae194` have paths
  through archive-pack presence, delta-value counts, run segments, overflow
  chunks and pack prune cursors. Only archive candidate selection and cursor
  updates are represented in Rust. The payload deletion transaction and its
  precondition chain remain unresolved. The individual observed SQL statements
  are retained under [`sql`](sql), including archive presence, value count,
  segment mutation, and deletes.
  C pseudocode is in [`query04`](query04) and [`query05`](query05).
- `StoredHistory::local_checkpoint_is_due` at `0x105d65874` looks up a
  timeline's local checkpoint state and compares a requested positive packing
  count (clamped to at least one) with its stored threshold.
  `Client::enqueue_checkpoint_packing` at `0x1061238f4` deduplicates
  per-history queued work before spawning one background task.
  `StoredHistory::validate_checkpoint_packing` at `0x105d68bd0` checks
  candidate interval identity and calls `HistoryDag::version_reaches` before
  accepting a candidate version. The interval's complete type and task body
  remain under reconstruction; no Rust candidate installer is claimed. See
  [`query06`](query06) and [`query07`](query07).

## Verification and limits

`RUSTC_WRAPPER=/Users/meoyawn/.cargo/bin/kache cargo test --offline -p
deltadb-core-recovered checkpoint::` passed ten focused tests. They check the
header's byte order and reserved `D` prefix, the cached-base byte layout,
manifest evolution rules, nested record fields and OID width, scratch/worktree
envelopes, install
frontier behavior, publication phase compare-and-swap, evolution attachment
guards, builder dirty-sequence protection, and archive retention/cursor
guards. Tests are
anchored to original assembly and SQL, not generated expected values from the
Rust implementation. `python3 analysis/design/checkpoint/verify_sql.py`
executed fourteen exact binary SQL statements against six exact recovered
CREATE TABLE statements and one exact index using SQLite 3.51.0; all fourteen
asserted outcomes passed.
This independent SQL execution checks our state-transition interpretation,
but it does not run the original DeltaDB functions. C and assembly are
decompiler output and machine code, not original Rust source.

The separate native oracle executed original function `0x1062f694c` for
publication phase inputs 0–5. Each returned success tag zero and the same
numeric phase byte as the Rust decoder. The
[execution receipt](../oracle/checkpoint-phase-receipt.json) records the
original function's code hash, harness hash, ABI, and all six outputs. Invalid
phases enter an external error formatter and were not run.
The oracle also executed the original UUID leaf encoder `0x105e0367c` on
four byte fixtures, including exact-capacity and prefixed Vec cases. The
[UUID receipt](../oracle/uuid-codec-receipt.json) records exact `c4 10` and
16-byte payload outputs; the cached-base composite encoder remains supported
by static native evidence, not by an unchanged-original-code oracle run.

The Rust scheduling types are a local projection of SQL rows; they do not
persist data or substitute for DeltaDB's SQLite backend. The history key and
timeline actor fields remain raw SQLite integers until their interning and
causal layouts are integrated with `causal.rs`. The DAG install projection
omits the backend's existing-materialization decision and the StoredHistory
snapshot/pin manager. Complete checkpoint object encoding, scratch buffer and
worktree decoding, snapshot application, archive payload deletion, crash
recovery, publication phase meaning, and remote acknowledgement are
substantial remaining proof obligations.

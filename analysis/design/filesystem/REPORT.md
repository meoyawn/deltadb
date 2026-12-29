# DeltaDB file-tree and worktree projection: recovered contract

This report refers to `Delta.app/Contents/MacOS/delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
The C files linked below are decompiler pseudocode, not source; the instruction
receipts in `query06-asm/` and `query07-asm/` are independent machine-code
checks. [filesystem.rs](../../../recovered/deltadb-core/src/filesystem.rs) is
an executable Rust reconstruction of the proven pieces, **not** a complete
substitute for DeltaDB's file tree or disk sync.

## Native-function to Rust map

| Native function | Observed mechanism | Rust implementation | Confidence |
| --- | --- | --- | --- |
| [`0x10062e8d4`](query03/10062e8d4.c), [`0x10062e674`](query03/10062e674.c), [`0x106d420b8`](query10/106d420b8.c) | `InodeId` encodes two MessagePack fields: a nested delta identity followed by a `u32` ordinal; decoder consumes surplus fields and errors if the ordinal is missing | `InodeId::{encode_versioned,decode_versioned}` | High for the two-field form and missing-field error |
| [`0x105c63f78`](query06-asm/105c63f78.assembly.json) | Inode ordering compares delta counter, actor tag and actor payload, then ordinal | `InodeId::cmp` through `DeltaId::cmp` | High for ordinary actor tags 0 and 1 |
| [`0x105c60f24`](query01/105c60f24.c), [instruction bytes](query06-asm/105c60f24.assembly.json), [`0x105c60b30`](query21/105c60b30.c), [`0x105c5a414`](query01/105c5a414.c) | The owner vector has 0x58-byte records. Matching inode: replace order key, delta, and active byte only when incoming key is at least the stored key. New inode: append active record. Both worktree and durable upsert callers pass the selected inode location's rank, or zero when absent. | `PathOwners::insert` | High for local update and observed caller key source |
| [`0x1006a28f8`](query11/1006a28f8.c), [instructions](query12-asm/1006a28f8.assembly.json), [native oracle receipt](../oracle/owner-entry-receipt.json) | Selects the first active record, returns absence immediately for a tag-2 deletion marker; otherwise ranks later active records by record key, optional-inode counter/tag/payload and ordinal. The final tag-2 winner suppresses the path. | `PathClaim`, `PathOwners::resolve_path` | High for the deletion/presence branches; equal-tag marker payload ordering not needed for path presence |
| [`0x105c5d6fc`](query01/105c5d6fc.c) | Removing one path owner clears the active byte at offset 0x50; the enclosing tree path is reinserted only if a selected live owner remains | `PathOwners::deactivate` and `has_active_owner` implement the local record effect | High for record effect; incomplete tree mutation |
| [`0x105c5d614`](query02/105c5d614.c) | `inode_id_for_path` checks the first active record's deletion tag before the inlined owner-selection fold | `PathOwners::resolve_path` | High for the marker short circuit; native call path |
| [`0x105c64bf8`](query14/105c64bf8.c), [`0x105c5b3f0`](query01/105c5b3f0.c), [complete instructions](query22-asm/105c5b3f0.assembly.json), [native oracle receipt](../oracle/cycle-edge-receipt.json) | `resolve_cycle` copies candidate `InodeLocation` rank at 0x58 into `CycleEdge` offset 0xc0. The comparator ranks that field normally, then reverses the proposed parent at 0x00, name at 0xb0/0xb8, and target child at 0x28. The binary heap pops highest location rank, with the smallest tie-break tuple first. | `CycleEdgePriority::cmp` | High for priority, rank source, and parent/child field roles; full repair not yet implemented |
| [`0x105c63ca8`](query16/105c63ca8.c), [`0x105c64308`](query16/105c64308.c), [native oracle receipt](../oracle/inode-location-receipt.json) | The 0x60-byte `InodeLocation` ranks by effective rank at 0x58, parent presence, location delta at 0x28, then name. Equality checks the full parent identity, delta, name, and rank; two absent locations compare equal. | `InodeLocation::{compare_priority,eq}` | High for scalar branches, eight original-code vectors; tied string/actor `memcmp` paths remain static-only |
| [`0x105953860`](query18/105953860.c) | `relocate_inode`'s B-tree update finds an equal location or appends an unseen one, then selects the last maximum location | `InodeLocations::record_relocation` | High for the location vector mutation; enclosing tree update separate |
| [`0x10595329c`](query19/10595329c.c) | `resolve_cycle`'s B-tree update finds/appends a candidate location and selects its index, even when it is below the maximum | `InodeLocations::select_cycle_location` | High for the selected-index mutation; candidate generation unresolved |
| [`0x1059544b0`](query19/1059544b0.c), [`0x105c3d0c4`](query15/105c3d0c4.c) | Revert restores the maximum location for a live inode; pending-cycle detection compares that maximum with the currently selected location | `InodeLocations::{revert_cycle_break,has_pending_cycle_break}` | High for the local state transition; subtree effects separate |
| [`0x105c5e734`](query20/105c5e734.c), [`0x105c5da20`](query20/105c5da20.c) | Project the selected location's parent into a separate child-edge tree, suppressing deleted, empty, parentless, and self-parent cases; a changed parent removes the old `(parent, child)` key and upserts the new one | `InodeLocations::projected_parent`, `child_edge_mutations` | High for local edge projection/update |
| [`0x105c5ada4`](query01/105c5ada4.c) | Walks each inode's *maximum* location parent, tracks visited inode IDs, extracts the repeated suffix, and reports it only if the queried inode belongs to that suffix; visible root, missing/deleted/empty inode, or parentless location terminates the walk | `preferred_cycle_members` | Medium-high: static native control flow; no original-code graph oracle |
| [`0x105cdf228`](query04/105cdf228.c), [instruction bytes](query07-asm/105cdf228.assembly.json), [`0x105dac944`](query09/105dac944.c) | Final path component is lowercased, recomposed with NFC, then checked against siblings; exact spelling and an optional existing full path are exempt | `folded_file_name`, `conflicting_sibling_path` | High |
| [`0x106057380`](query02/106057380.c) | A UTF-8 check precedes scanning for NUL/CR/LF; return values 0, 1, 2 distinguish clean LF text, uniform CRLF text, and binary/mixed endings | `classify_clean_text_endings` | Medium: static control-flow recovery, no native differential oracle |

The target's `InodeId` representation is 40 bytes: a 32-byte `DeltaId`
(8-byte counter plus tagged actor identity) and a four-byte ordinal at offset
0x20, with padding. The actor representation and its ordering are separately
recovered in `causal.rs`; the MessagePack primitives are in `codec.rs`.
`InodeId::encode_versioned` writes `0x92` for the outer array and again for the
nested delta ID before the actor and ordinal. The Rust decoder rejects a
one-field array: native `0x10062e674` calls `0x106d420b8`, a closure that
constructs an error message rather than a default ordinal.
The encoder's canonical unsigned markers round-trip. The native decoder calls
`rmp::decode::read_intm`; acceptance of noncanonical signed-positive markers
has not been compared with this Rust decoder.

`FileTreeEntry::insert_owner` receives a separate `u64` key and `DeltaId`.
Both `upsert_entry_owner_with_kind` instantiations at `0x105c60b30` and
`0x105c5a414` obtain the key from the selected `InodeLocation::rank`, or pass
zero when the inode or its selected parent is absent. The broader semantic
meaning of that rank has not been proven, so the
Rust field is named `order_key` rather than `timestamp`. The byte comparison in
`0x105c60f24` accepts equality, which allows a same-key update to reactivate
an inactive owner. A lower-key update leaves even the active flag unchanged.
The path winner is selected by **record key first**, then optional-inode
identity. The inlined symbol name in `inode_id_for_path` suggests an inode key,
but the instructions of `owner_entry` compare offset 0 before offset 8. The
native oracle independently confirms that a later deletion marker with a
larger record key defeats a live claim, while one with a smaller key does not.
The first active marker is a special short circuit: it suppresses the path
even if a later active live record has a larger key. An inactive marker does
not enter the selection.

The marker is an `Option<InodeId>::None` representation with actor tag 2 at
record offset 0x10. Native comparison reads the eight-byte field at offset
0x08 even for a marker. `PathClaim::DeletionMarker` retains this raw
comparison counter; the Rust model does not assume that it is a meaningful
delta timestamp. When record key and counter tie, tag 2 outranks live actor
tags 0 and 1. The native oracle exercises this tied-key branch without taking
its external `memcmp` call. An equal-tag, equal-counter comparison between two
markers may inspect their residual payload, but either winner still deletes
the path, so `resolve_path` preserves the observable presence result.

## File tree, disk tree, and Git boundary

The in-memory file tree is keyed by inode identity and has separate child-edge
and path-owner indexes. [`relocate_inode` at `0x105c5c5f0`](query01/105c5c5f0.c)
collects descendants and prior paths, updates the inode and child edge, reverts
pending cycle breaks, computes cycle members, resolves a cycle if present, and
then captures paths again to produce changes. The local inode-location state
machine is recovered in Rust: relocation retains earlier locations and selects
the maximum, cycle repair selects a specific candidate, and a later revert
restores the maximum without deleting that candidate. `has_pending_cycle_break`
compares selected and maximum with **full location equality**, which is
stricter than the location priority comparison; two different parents can tie
in priority yet still count as a pending break. The selected-index operations
are visible in the inlined B-tree callbacks, not inferred from method names.
After each selection change, `child_edge_for_inode` derives an optional parent
edge from the selected location. It suppresses a self-parent edge; then
`update_child_edge` removes the prior `(parent, child)` key and inserts the
new one. This produces an executable path from competing rename locations to
the graph edge that traversal sees. The enclosing `FileTree` also refreshes
path-owner and descendant indexes, which remain outside this local model.
`cycle_members` examines maximum locations rather than those selected repair
edges; it retains only a cycle containing the requested inode. Thus a repair
selection can hide a cycle in the projected child-edge tree while the preferred
location graph still identifies the same cycle for a later reconciliation.

The complete [`resolve_cycle` instruction listing](query22-asm/105c5b3f0.assembly.json)
clarifies the candidate graph. Its outer loop copies each cycle-member inode
into stack offsets `0x250..0x270` (`0x105c5b480..0x105c5b48c`), then walks
that inode's 0x60-byte locations, skipping absent parents (`0x105c5b4f0..0x105c5b508`).
The candidate edge receives the location's proposed parent at offset 0
(`0x105c5b5b4..0x105c5b5c0`, `0x105c5b694..0x105c5b698`), the cycle-member
child at offset 0x28 (`0x105c5b5c4..0x105c5b5d8`, `0x105c5b674..0x105c5b690`),
the location at offset 0x50, and its rank at 0xc0. The parent is looked up in
the cycle-member set. A candidate whose parent is inside that set goes into a
`HashMap<InodeId, Vec<CycleEdge>>` bucket keyed by parent; one with a parent
outside the set enters the `BinaryHeap` directly (`0x105c5b5fc..0x105c5b64c`).
On heap pop, the child ID from edge offset 0x28 is the B-tree update key:
`0x105c5bc08..0x105c5bc18` copies it, then `child_edge_for_inode` at
`0x105c5bc28` and the B-tree update at `0x105c5bc5c` both use it. The update
callback selects the edge's candidate location; the caller refreshes its
child-edge and pending-break indexes, then releases the bucket for that child
into the heap (`0x105c5bd38..0x105c5bda4`). This is a priority-guided
propagation from an alternative parent outside the preferred cycle. The exact
Rust orchestration of the bucket/heap loop remains the next implementation
step; no complete `FileTree` mutation is claimed yet.

`derive_inode_path` at
[`0x105c5d1a4`](query01/105c5d1a4.c) follows parent edges and has a 0x400
depth guard. The full candidate-edge orchestration, descendant/path-index
maintenance, and emitted path-delta forms are not yet reconstructed, so the Rust module stops at
the local location-vector mutation rather than claiming a complete relocation.

The disk projection uses a separate `FsTree`: [`relocate` at
`0x105ccc78c`](query04/105ccc78c.c) checks target/parent relationships and
descendant cycles, then rewrites shadow-tree mappings. The worktree computes
desired paths and deltas at [`0x105cd0884`](query04/105cd0884.c) and
[`0x105cdaa04`](query04/105cdaa04.c). It sorts disk changes at
[`0x105cd2c60`](query04/105cd2c60.c) using two path maps and a stable
sort-by-key closure; the full priority table and depth direction for every
change variant are unresolved. This means disk application order and complete
Git materialization cannot currently be reproduced safely from the recovered
Rust. Symlink resolution appears separately at
[`0x105cdb3d8`](query04/105cdb3d8.c), likewise not implemented.

For text entering the tree, [`FileContents::from_clean_bytes` at
`0x10605720c`](query08/10605720c.c) first checks UTF-8, then calls the
line-ending classifier at [`0x106068c14`](query02/106068c14.c); it can retain
the original bytes or allocate an Arc of transformed bytes. The independent
`clean_text_endings` function at `0x106057380` yields the three-way rule
implemented above. [`LineEnding::text_bytes` at
`0x106052fb0`](query02/106052fb0.c) expands LF to CRLF for one variant and
copies the bytes for the other. The enum-to-storage mapping across all callers
has not been fully checked. A binary or mixed-endings file should not be
treated as canonical text merely because it contains newlines.

The case-fold helper's constructors use the same generic
`Recompositions<Chars>` type for NFC and NFKC, so the name alone is
insufficient. The inlined collector at [`0x105dac944`](query09/105dac944.c)
reads the compatibility discriminator from iterator offset 0x58 and takes
`compatibility_fully_decomposed` when its low bit is one; otherwise it calls
`canonical_fully_decomposed`. The caller constructs that iterator at stack
`sp+0xa8` and stores zero at `sp+0x100` in the
[`0x105cdf228` instructions](query07-asm/105cdf228.assembly.json) — exactly
offset 0x58. This identifies **NFC**, not NFKC. The dependency version is
pinned to `unicode-normalization 0.1.25`, observed in
`analysis/dependency-hints/delta-app.json`.
`conflicting_sibling_path` accepts valid, already-isolated UTF-8 path/name pairs; the
original's `RelPath` parsing and snapshot enumeration remain outside that API.

## Verification and limitations

The eight focused Rust tests cover nested InodeId bytes and surplus fields,
record-key owner priority, native-oracle deletion-marker branches,
location priority versus full equality, the relocation/cycle/revert transition,
cycle membership on the preferred parent graph,
canonical-equivalent sibling collisions, and mixed/binary line endings. They
pass under `RUSTC_WRAPPER=kache cargo test -p
deltadb-core-recovered filesystem::tests --offline`. These are reconstruction
tests against static native control flow plus the separate
[`owner_entry` original-code oracle](../oracle/owner-entry-receipt.json).
The full `deltadb-core-recovered` package passes 68 unit tests and doc tests
with the same kache wrapper and offline mode; the focused filesystem run
passes all eight.
The independent [`Rust/original differential receipt`](../oracle/rust-compare-receipt.json)
passes all eight path-owner vectors, seven `CycleEdge::cmp` vectors, and eight
`InodeLocation::cmp` vectors against copied original machine code. None
of those vectors enters an external `memcmp` call.
`clean_text_endings` calls Rust's UTF-8 verifier, so
the standalone leaf oracle cannot invoke it without relocating dependent code.

Remaining high-impact unknowns are marker creation/removal callsites, cycle
candidate membership and selection beyond the ranked heap, parent-child
edge/path-index maintenance around the recovered cycle update, the complete
disk-change priority table, Git object encoding, and
checkout side effects. Those are intentionally excluded from executable Rust
until the corresponding native call paths or differential fixtures support
them.

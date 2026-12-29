# DeltaDB text and fragment design: recovered slice

Input: `Delta.app/Contents/MacOS/delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
This report treats generated pseudocode as evidence, never as original Rust.
The executable recovery is
[`recovered/deltadb-core/src/text.rs`](../../../recovered/deltadb-core/src/text.rs).
Each function there cites the original native address. C evidence and tool
receipts are in `query01` through `query17` in this directory.

## What the binary establishes

DeltaDB text is organized around **insertion lineages and fragments**.
`FragmentId<D>` is 48 bytes: an 8-byte source offset and a 40-byte
`InsertionId<D>`. The latter comprises a 32-byte `delta_id` and a boolean
`is_base` at offset 32. The original field names come from the native
`Debug::fmt` implementation (`0x1009a6230`): its field-name strings are
`delta_id` and `is_base`. The versioned encoder writes MessagePack
array-of-two: nested DeltaId, then a bool (`0x10616fc5c`); the decoder
(`0x10616f97c`) requires a bool. Generated C branches on value 2 in a
merge helper (`0x100924ea4`), but the codec does not admit it as a valid
InsertionId. The exact operational scope of “base” remains to be traced.
One deletion does
not erase a fragment. `Fragment::delete`
(`0x100998128`) binary-searches an ordered set of 32-byte delta IDs and
inserts only if absent. Visibility routines skip fragments with a nonempty
deletion set (`0x10097a164`, `0x100941d5c`). This is a retained tombstone,
not a mere patch against current text.
`FragmentIndex::new` (`0x105c4ad20`, also the storage-allocator
instantiation `0x105c43cf4`) takes a DeltaId and pushes an initial
fragment with `InsertionId { delta_id, is_base: true }`, source offset zero,
unbounded `Length`, and no deleting IDs. Its `empty` constructor
(`0x105c4af24`) initializes the indexes without that fragment. This grounds
the name `is_base` in an actual constructor, beyond Debug metadata. The
bounded Rust constructor is `initial_base_fragment`; it does not build the
native indexes.

A fragment split (`0x100979f48`) resolves its insertion lineage, rejects a
position beyond a finite fragment, leaves an existing boundary alone, then
clones the fragment, makes the left length finite, and gives the right part a
new source-offset ID. The split is registered in the fragment-ID index. The
recovered Rust implements this on a `Vec` to isolate the invariant; the
native storage is a summarized B-tree with a separate ID index.
`join_distinct_merge_insertions` (`0x100924ea4`) walks an incoming
insertion-ID B-tree and adds IDs absent from the receiver. The recovered
vector implementation preserves that set join, including the distinction
between base and non-base insertion IDs.
The persistence registration trace separately constructs `Fragment`,
`FragmentId`, `FragmentAlias`, and `DistinctMergeInsertionId` B-tree families,
and their `Buffer*` counterparts, with parent and ID maps. It also registers
`RetainedInsertionRuns`, `MergeInsertionEntries`, and `InsertionExtentEntries`
as separate families
([registration candidates](../schema/registration-candidates.json)). This
confirms that fragments, aliases, and insertion-run bookkeeping are durable
indexes, rather than only temporary merge-plan vectors.
The `Fragment<DeltaId>` versioned encoder (`0x105c1b7b0`) writes a
MessagePack array-of-three: nested `FragmentId`, `Length`, and an array of
deleting delta IDs. `FragmentId` writes `[InsertionId, source_offset]`;
`Length` (`0x105c1ec58`) writes unbounded as scalar `1` and finite `n` as
`[0, n]`. This persisted envelope is independent evidence for the fields
represented in the Rust model. The corresponding decoder (`0x105c1b48c`)
requires all three fields and skips surplus array items. The recovered Rust
includes the canonical MessagePack writer and reader for
`InsertionId<DeltaId>`, `FragmentId<DeltaId>`, `Length`, and
`Fragment<DeltaId>`. The reader accepts surplus array members where the
native decoders consume them (`0x10616f97c`, `0x10096135c`,
`0x105c1b48c`). It models valid deletion IDs as a sorted, deduplicated
set; it does not preserve malformed wire arrays with out-of-order or
duplicate deleting IDs. The native `Length` enum reader (`0x105d8d314`)
accepts a wider unsigned encoding of scalar variant `1`, and
`read_int::<u64>` (`0x105d9faa8`) accepts nonnegative signed integer markers
for finite length and source offset. The Rust readers accept those forms;
the writers emit canonical unsigned markers. The unchanged native
`read_int::<u64>` matched the shared Rust decoder on 11 valid vectors,
including nonnegative signed markers and trailing-byte consumption
([receipt](../oracle/read-int-receipt.json)).

`edit_plan::visible_spans` (`0x100941d5c`) seeks at the visible start
coordinate, skips deleted fragments, clips each live fragment against the
requested half-open interval, adjusts its source offset, and checks that
emitted span lengths sum exactly to the requested length. The similar
`visible_fragment_ranges_in_range` (`0x10097cc1c`) independently emits
56-byte `(length, FragmentId)` records. The Rust slice implementation
preserves the clipping and exact-coverage behavior, but does not reconstruct
the B-tree cursor or all of its sentinel cases.
The alias resolver also uses a small boundary primitive,
`alias_span::clip_at_range` (`0x10618d620`). Before a range's start it clips
the candidate length to that start and returns false. Inside a finite range
it clips to its exclusive end and returns true; at or beyond the end it
returns false without shortening the length. An unbounded end returns true
once the start is reached. This rule was matched against the unchanged native
function on ten vectors, but it does not establish the alias graph's
traversal policy. The replayable native receipt is
[`alias-clip-receipt.json`](../oracle/alias-clip-receipt.json).

Content is projected from insertion-backed references. A 64-byte content
reference has source offset (8), insertion ID (40), bound tag (8), and bound
value (8). `content_splice::coalesce_refs` (`0x100941bbc`) merges references
only when their insertion IDs match, the prior bound is finite, and the next
source offset equals prior source offset plus prior finite length. If the next
bound is unbounded, the merged bound becomes unbounded; finite lengths are
added with overflow checking. Overflow of the *source-end adjacency probe*
merely prevents merging. `content_projection::append_content_span`
(`0x105ddb53c`) additionally ignores zero-length finite spans, requires
`is_base = true` for an unbounded span, and rejects source-end
overflow before appending.
`coalesce_insertion_runs` (`0x105ddacf4`) uses 24-byte records
`(source_start, stored_start, length)`: source ranges must be ordered and
disjoint; runs merge only when adjacent in **both** logical and stored byte
coordinates. These are distinct coalescing passes in distinct stages.

The source text path normalizes bare CR and CRLF to LF
(`normalize_inserted_text`, `0x10618cd8c`) and maps source byte offsets by
subtracting complete CRLF pairs before the queried offset
(`normalized_offset`, `0x10618cb04`). The latter was checked against
unchanged original machine code on 14 vectors by the native-oracle agent,
including offsets past the text length and SIMD boundaries. The replayable
receipt is [`text-offset-receipt.json`](../oracle/text-offset-receipt.json).

## Edit to merge to projected text

The call structure below is directly visible in the named native functions;
the numbered stages are an **inference from the call graph**. The Rust module
implements the bounded operations named above, not the entire flow.

1. `WorktreeTextFile::edit` (`0x1009314e0`) delegates to the fragment edit
   and content path. `FragmentIndex::apply_edit` (`0x100923228`) first
   converts proposed edits into small range records and validates ordered,
   in-bounds ranges before calling `edit_plan::apply_ranged_edit`
   (`0x100942620`). `validate_edit_ranges` (`0x1014fa678`) requires
   `previous_end <= start <= end`, then checks a finite source bound;
   adjacent and empty half-open ranges pass. It reports the failing edit
   index in the native error, which the recovered slice does not yet carry.
2. The edit planner resolves left and right anchors
   (`resolve_anchor`, `0x100941f98`), obtains exactly covering visible spans,
   checks insertion overlap and reuse, and uses `parent_observed`
   (`0x10094231c`) to ask whether a parent seal is observed. It calls
   `alias_span::resolve_span_inner` (`0x100940168`) and
   `receiver_coverage` (`0x10093fe14`) to map source lineage to a receiver.
   The function splits fragments, updates deletion/content ranges, records
   new fragment IDs and aliases, and composes a patch. These calls and branch
   conditions occur in `query02/100942620.c`; their complete state machine
   has **not** been translated.
3. `WorktreeFragmentJoin::merge` (`0x10097f5f8`) compares result and
   incoming fragment streams by source position and insertion identity. It
   dispatches to `join_result_fragment` (`0x10097e29c`) and
   `join_incoming_fragment` (`0x10097ee24`), splitting aligned pieces and
   calling `Fragment::delete` when a newly joined span is removed. It also
   records alias mappings and adjusts visible lengths. This is an
   insertion-aware join with tombstone preservation; the precise tie rule
   for every concurrent insertion remains open. Its **aligned shared-span
   branch** clones the deletion set chosen by the merge hunk. If that set is
   empty and the branch requests suppression, it inserts the current merge
   delta ID (`0x10097f5f8`, around the calls to `Fragment::delete`). The
   B-tree update closure (`0x1008503b8`) replaces the result's deletion set
   and recomputes visible length, skipping replacement if sets are equal.
   For a new incoming span, the merge loop likewise copies the selected
   fragment lineage and deletion IDs, and tombstones it only when it was
   visible and suppression is requested. The
   Rust `join_aligned_shared_fragment` and
   `materialize_incoming_merge_fragment` implement these branches for an
   aligned shared span or full incoming span, respectively, with explicit
   selected-side inputs; they do not choose a winner.
   Tombstones can also be removed by a later merge decision:
   In one bounded branch, `join_result_fragment` (`0x10097e29c`) invokes the
   deferred-undelete indexed update when the selected result fragment carries
   deletion IDs and its processed span reaches the branch's boundary.
   Its leaf closure (`0x100850684`) sets the appropriate SmallVec deletion
   count to zero and recomputes the B-tree visible-length summary. The Rust
   `Fragment::apply_deferred_undelete` captures the leaf mutation after the
   caller has already matched the target; the index lookup and scheduling
   condition are still outside the recovered slice. The bounded predicate
   in `target_fragment_for_result` (`0x10097f478`) requires the candidate
   insertion ID to match the result's and its source interval to contain
   the result source start, with an exclusive finite end. The Rust
   `target_fragment_covers_result_source` implements that predicate after
   valid cursors have been supplied.
   The distinct-insertion branch does establish a deterministic dispatch
   order: it compares DeltaId timestamp, ActorId tag and 16/20-byte payload,
   then `is_base`. When the incoming ID is greater, it invokes
   `join_incoming_fragment` first; when smaller, `join_result_fragment`
   first. Equal IDs enter source-offset alignment. This is visible in
   `query04/10097f5f8.c` at the comparison branch and confirmed by focused
   ARM64 instructions at `query11/10097fc30.assembly.json` (`b.le` selects
   result first, positive comparison calls `join_incoming_fragment`). The
   fast equality gate at `query13/10097fb00.assembly.json` compares the
   actor/delta fields and `is_base` before taking source alignment.
   The recovered `select_merge_insertion_cursor` implements this ordering using
   the separately verified `DeltaId::Ord`. It does not claim that the first
   dispatched insertion always wins the final visible content: deletion sets,
   seals, and diff3 hunk decisions still act afterward.
   On equal insertion IDs, it compares the current source offsets
   (`0x10097fb60`). An incoming prefix before the result is advanced by the
   smaller of the offset gap and incoming remaining extent. A result prefix
   before the incoming cursor is passed to `join_result_fragment`; equal
   offsets enter the shared-span branch. This is implemented as
   `select_shared_insertion_step`. The executable
   `plan_fragment_merge_step` combines this alignment with the descending
   insertion-ID comparison using two current fragments and their consumed
   source bytes. It returns the next native helper class to invoke; cursor
   advancement and B-tree mutation remain the caller's responsibility.
4. `WorktreeTextFile::apply_merge_inner` (`0x10092d8bc`) uses that fragment
   join, imports missing insertion backing, joins aliases, and applies a
   content plan to a rope. `prepare_text_merge` (`0x1009356e8`) calls
   `diff3::diff3_hunks<RopeLineTokens>`, captures base/source content, and
   builds incoming merge hunks. `content_projection::plan_content_changes`
   (`0x10093b474`) walks B-tree changes between versions, calls
   `project_source_span` (`0x10093af50`), validates base lineage, and
   appends content spans; `apply_content_plan` (`0x100989cd0`) mutates the
   cached rope. The lineage checks reject ambiguous or missing mappings,
   as evidenced by native error strings
   `invalid_content_projection`, `ambiguous_alias_mapping`,
   `invalid_alias_mapping`, and `invalid_edit_mapping`.

## Source map and proof limits

| Native function | Recovery | Evidence |
| --- | --- | --- |
| `0x100924ea4` join_distinct_merge_insertions | Insertion-ID set union | `query04/100924ea4.c` |
| `0x1014fa678` validate_edit_ranges | Ordered, bounded edit precondition | `query06/1014fa678.c` |
| `0x100998128` Fragment::delete | Ordered, idempotent tombstone set | `query03/100998128.c` |
| `0x10097f5f8` aligned shared-span and incoming-span branches | Selected deletion-set replacement and conditional merge tombstone | `query04/10097f5f8.c` |
| `0x10097fc30` merge comparator branch | Descending insertion-ID dispatch | `query04/10097f5f8.c`, `query11/10097fc30.assembly.json` |
| `0x10097fb60` same-insertion branch | Source-offset prefix alignment | `query04/10097f5f8.c`, `query12/10097fbc0.assembly.json` |
| `0x1008503b8` join_shared_fragment B-tree update closure | Replaces deletion set, refreshes visible summary | `query10/1008503b8.c` |
| `0x100850684` deferred-undelete B-tree update closure | Clears deletion set and refreshes visible summary | `query10/100850684.c`, `query04/10097e29c.c` |
| `0x10097f478` target_fragment_for_result | Indexed target lookup and same-lineage coverage guard, no full translation | `query15/10097f478.c` |
| `0x105d8d314`, `0x105d9faa8` MessagePack enum/int readers | Wider unsigned scalar and nonnegative signed integer payloads accepted | `../audit/enum_variant/105d8d314.c`, `../audit/inty/105d9faa8.c` |
| `0x100979f48` split_at_fragment_id | Boundary, lineage, and split semantics | `query03/100979f48.c` |
| `0x100941d5c` visible_spans | Clipping and exact coverage | `query01/100941d5c.c` |
| `0x10618d620` clip_at_range | Alias-span boundary clipping | `query07/10618d620.c`, `../oracle/alias-clip-receipt.json` |
| `0x100941bbc` coalesce_refs | Same-source adjacency | `query01/100941bbc.c` |
| `0x105ddb53c` append_content_span | Projection guard and coalescing | `query01/105ddb53c.c` |
| `0x105ddacf4` coalesce_insertion_runs | Dual-coordinate adjacency | `query01/105ddacf4.c` |
| `0x105c1b7b0` Fragment versioned encoder | Persisted `[FragmentId, Length, deletions]` | `query08/105c1b7b0.c` |
| `0x105c1b48c` Fragment versioned decoder | Required fields and forward-compatible surplus skip | `query08/105c1b48c.c` |
| `0x101925dc0` FragmentId versioned encoder | Nested `[InsertionId, source_offset]` | `query09/101925dc0.c` |
| `0x10096135c` FragmentId versioned decoder | Nested ID, source offset, surplus skip | `query14/10096135c.c` |
| `0x105c1ec58` Length versioned encoder | Unbounded `1`, finite `[0,n]` | `query09/105c1ec58.c` |
| `0x105c1ea9c` Length versioned decoder | Reads enum variant and finite number | `query09/105c1ea9c.c` |
| `0x10616fc5c`, `0x10616f97c` InsertionId codec | `[DeltaId, bool]` with required bool and surplus skip | `query14/10616fc5c.c`, `query14/10616f97c.c` |
| `0x1009a6230` InsertionId Debug::fmt | Original `delta_id` and `is_base` field names | `query16/1009a6230.c`, binary strings `0x10779000a`, `0x10778fd47` |
| `0x105c4ad20`, `0x105c43cf4` FragmentIndex::new | Initial unbounded base fragment from supplied DeltaId | `query17/105c4ad20.c`, `query17/105c43cf4.c` |
| `0x105c4af24` FragmentIndex::empty | Indexes created without initial fragment | `query17/105c4af24.c` |
| `0x10618cd8c` normalize_inserted_text | CR/CRLF normalizing transformation | `query02/10618cd8c.c` |
| `0x10618cb04` normalized_offset | Offset mapping | `query01/10618cb04.c`, `../oracle/text-offset-receipt.json` |
| `0x100942620` apply_ranged_edit | Call graph and guarded cases only | `query02/100942620.c` |
| `0x10097f5f8` WorktreeFragmentJoin::merge | Call graph and alignment/deletion cases only | `query04/10097f5f8.c` |
| `0x10093b474` plan_content_changes | Cursor/diff flow only | `query02/10093b474.c` |

**Open obligations.** Trace non-base insertion constructors and
resolve the generated tag-2 branch; the alias graph traversal and
cycle/ambiguity rules;
the exact concurrent insertion ordering and effective-seal handling; the
complete `apply_ranged_edit` and `WorktreeFragmentJoin::merge` state
machines; B-tree summaries and cursor behavior; payload backing and rope
projection edge cases. Until these are done, this crate is an executable
mechanism recovery, not a drop-in DeltaDB clone.

Validation: `cargo test --offline -p deltadb-core-recovered` with the
workspace `rustc-wrapper = "kache"` passed 72 crate tests on 2026-10-18,
including the native-derived Fragment MessagePack byte contract. That run
preceded the final `delta_id`/`is_base` rename and initial-root constructor;
rerun after formatting those latest edits.

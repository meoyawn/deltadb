# Independent design-recovery audit

Scope: handwritten `recovered/deltadb-core` Rust versus cited original-address
C pseudocode and native-byte evidence in this workspace. The input is the pinned
`delta-app` SHA-256 `50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
This is an active audit as modules are being written; a source-map address and a
passing unit test alone do not prove behavioral equivalence.

## Findings sent to owners

1. `Clock::reserve` in `src/causal.rs` initially returned a `Vec<DeltaId>`.
   Original `Clock::reserve` at `0x10629d6b0` writes each iteration to the same
   single return destination while advancing the timestamp. That supports one
   returned ID, the last reserved, rather than a vector. The owner corrected
   the API after assembly inspection. The unchanged original code was then
   executed for counts 1, 2, and 3; its returned ID and next counter agree
   with the correction (`../oracle/clock-receipt.json`). This was a material
   behavior and memory-shape discrepancy, not a style question.
2. The causal `Clock` translates a `parking_lot` raw mutex with
   `std::sync::Mutex::lock().expect(...)`. This adds poisoning failure after a
   caught panic; the original mutex has no poisoning. The owner changed the
   lock path to recover the inner guard after poison. The original reserve
   count-zero panic and release-mode wrapping arithmetic are documented.
3. `coalesce_content_refs` in `src/text.rs` initially rejected overflow of
   the previous reference's source-end adjacency calculation. Original
   `0x100941bbc` instead treats that overflow as failed adjacency and appends
   the next reference. The text owner corrected this and added an edge case to
   the existing projection test. Length-sum overflow after proven adjacency
   remains an error.
4. The first text split test claimed tombstone retention but initially marked
   both halves deleted only *after* the split, so it could pass if the split
   discarded the original deletion set. The text owner revised it to seed a
   deleted fragment before the split and assert both halves retain its ID.
5. The schema test's seven-byte ClientState fixture is a constructed valid
   LZ4 literal block for `91 80`, checked with the recovered crate. No original
   target output for that input was captured. The schema report states this
   limitation, but the test name/comment calls the exact bytes "observed" and
   implied target-byte equivalence. The schema owner renamed and clarified the
   test as a format fixture; an original-code compressor oracle remains open.
6. The first `common_ancestor_since_epoch` Rust draft drained a
   `BinaryHeap` through `drain()` on its early-exit path. Native
   `0x106297e4c` instead repeatedly pops the heap (`0x106298bfc` onward)
   and stores those IDs in descending order before replaying them backward
   through `HistoryVersion::observe`. Since observe removes the supplied
   parent frontier, arbitrary drain order can change the resulting frontier.
   The history owner replaced `drain()` with repeated `pop()` and added a
   chain-order regression test. The test checks this algorithmic ordering;
   it is not a native execution oracle.
7. The first `advance_timeline_head` draft checked direct admission and
   ancestor-sample replacement against a transformed head. Original
   `0x10629137c..0x1062914c0` and
   `0x106291208..0x1062912dc` read the pre-filter cloned head at
   `sp+0x4f0/0x510`; the filtered/observed head is a separate stack value.
   The history owner corrected both checks to use the original head. Further
   assembly inspection of `0x1062910a8..0x1062910ec` shows the transformation
   iterates that same old-head vector through closure #11 into an empty
   destination: it *filters old-head IDs*. The current Rust instead unions
   caller-supplied causal-parent IDs into the head. That can preserve IDs the
   native filter drops. The history owner corrected the projection to accept
   retained old-head IDs and added a dropped-ID regression case.
8. The new persisted text decoder accepts only canonical unsigned encodings
   in some fields. Native `rmp::decode::read_int::<u64>` at `0x105d9faa8`
   accepts nonnegative signed markers d0–d3; source offset at
   `0x10096135c` and finite Length at `0x105c1ea9c` call it. Native
   `read_enum_variant` at `0x105d8d314` accepts width-prefixed unsigned
   scalar variant 1 (`cc 01`) as Unbounded. Rust currently rejects those
   valid noncanonical forms; its canonical writer bytes remain supported.
   The text owner widened the affected decoders and added marker cases to the
   codec test.

## Boundaries verified so far

- `HistoryVersion::contains` at `0x105d57ea4` performs an exact binary search
  over sorted 32-byte IDs: u64 timestamp, actor tag, then 16/20-byte payload.
  The Rust value comparator and search direction align with the C path.
- `HistoryVersion::union` at `0x105d57bd4` extends, sorts ascending, and dedups.
  `observe` at `0x105d57c98` first calls a retain helper removing consumed
  IDs, then inserts by the same binary-search ordering. The Rust methods model
  those value transitions; they do not establish DAG ancestry semantics.
- `FileTreeEntry::insert_owner` at `0x105c60f24` scans 0x58-byte owner records
  for the same inode ID; a smaller incoming u64 key is ignored; equal or larger
  replaces key/delta and reactivates. Unseen IDs append. The current Rust model
  agrees with that slice. `inode_id_for_path` at `0x105c5d614` searches active
  owners by max inode ID. It also has a deletion marker case not represented by
  the model; the filesystem module labels that boundary as unknown.
- The replication cursor's projected guards match the branch ordering at
  `0x105e8ddb8` and `0x105ea340c`: generation equality first, exact next
  sequence (including zero from a null last-applied value), then announcement
  ceiling for advance; announcement monotonically raises the high-water mark.
  The Rust `ReplicaState` is an already-present row model, not a SQLite
  transaction or an implementation of the pack acknowledgement path.
- The replication pack prefix at `0x106f55bb8` writes a six-item MessagePack
  array, `bin8(16)` history UUID, generation, sequence, an optional predecessor
  encoded as `[]`/`[sequence-1]`, then the update array header. Rust returns
  this deliberately incomplete prefix; its fixture exercises both predecessor
  branches. The pack's sixth field and full codec remain unknown.
- Filesystem lowercase-plus-recomposition was initially ambiguous because
  NFC and NFKC share `Recompositions<Chars>`. The filesystem owner resolved
  this: the iterator begins at `sp+0xa8` in `0x105cdf228`, whose store of zero
  at `sp+0x100` is offset `0x58`; the collector at `0x105dac944` tests that
  offset and takes compatibility decomposition only when its low bit is set.
  Thus canonical recomposition/NFC is supported by the original call path.
- The schema registry uses 0x60-byte records. Its name lookup reads the first
  string at 0/8, type-key lookup compares words at 0x40/0x48, and
  `decoded_bytes` reads 0x50. The registration closure's compare/skip/append
  block at `0x1062e5350..0x1062e53f8` proves first registration per native
  type key wins. The generated 138 attempts / 75 keys are potential append
  alternatives, not a populated runtime registry. Repeated aliases share
  type keys, callback addresses, and decoded-byte metadata in the candidate
  table, consistent with that interpretation.
- The in-progress `common_ancestor_since_epoch` follows the native 64-bit
  per-input reachability masks, descending batch-ID heap, count of entries
  whose masks are incomplete, and reverse replay with `observe`. The epoch
  timestamp cut is enabled only when `epoch_version` returns a non-sentinel
  maximum. This audit checked the mask update and heap-drain ordering in
  original assembly and C, but not a native execution oracle for the whole
  routine. The Rust function receives already-resolved parent headers and
  epoch data, so it omits the original I/O/error and epoch lookup paths.
- `missing_causal_parent_ids` follows the availability filter in
  `0x106293ac8` / closure `0x1062a1af0`: a computed header parent is missing
  only if it is absent from the incoming batch-ID set, transactional storage,
  and the pending version for its timeline. This checks the computed header
  frontier, which may contain more than the authored base parent. The Rust
  callback makes the storage dependency explicit; it does not perform the
  original transaction.
- In `0x10628fe18` the tracked head at +0x60 is cloned. On the first header
  for an unmarked `WorktreeId`, closure `0x1062a096c` filters the cloned
  old-head IDs using staged coverage, actor coverage, and a storage lookup.
  The retained IDs are sorted/deduplicated before
  `HistoryVersion::observe` of the new batch. The full filter predicate is
  not yet represented in Rust. Later ancestor handling tests whether every
  header-parent ID was in the *unfiltered* prior head; a failed direct
  extension marks the key for the remainder of the insertion call.
- The central text merge cursor planner follows `0x10097fc30`: strictly
  greater incoming `(DeltaId, marker)` joins the incoming fragment, a lesser
  value joins the result, and equality enters source-offset alignment. The
  source-prefix lengths and selected deletion-set replacement in the new
  `text.rs` projection agree with the bounded native branches in
  `0x10097fbc0` and `0x1008503b8`. These operations do not establish a full
  byte-for-byte text merge oracle.
- The value-level object model matches `0x105d52000` register replacement
  only for a strictly greater DeltaId. The map insert/remove paths at
  `0x105cec288` / `0x105cec76c` discard parent-visible IDs while retaining
  concurrent values. With no parent snapshot, insert clears the old values
  and remove deletes the key. With a parent snapshot lacking that key, the
  old values survive. `MapValues::get` at `0x105d51e9c` selects the last of
  equally maximal IDs, agreeing with the Rust iterator tie behavior. This is
  an in-memory value projection, not a claim about persistent nodes.
- Native numeric decoding is split by callsite. DeltaId timestamps,
  LocalDeltaId local numbers, FragmentId offsets, and finite Length payloads
  call `rmp::decode::read_int::<u64>` at `0x105d9faa8`, which accepts
  nonnegative signed d0–d3 encodings. ActorId, object-ID, HistoryDelta, and
  Length discriminants call `versioned::read_enum_variant` at `0x105d8d314`;
  its variant-ID reader `0x105d8db18` accepts positive fixint and cc–cf
  unsigned encodings, but not d0–d3. The Rust codec now keeps separate
  numeric readers for these roles. Scalar enum variant 0 as `cc 00` remains
  an open acceptance edge in `HistoryDelta::decode_versioned` until corrected.
- The `delta_collections` hash-trie projection matches native 0x105a8f36c
  and 0x106f610c0 on its four-entry inline leaf, spill, 32-entry split,
  five-bit bitmap indexing, and stop-splitting depth seven. Native
  `ArcNode::make_mut` at 0x1002d193c has the same strong/weak count copy-on-
  write branches as the modeled `Arc::make_mut`. The B-tree leaf's parallel
  32-slot append is supported by 0x1008c8ebc; that native method also has a
  conditional secondary-index insert which the Rust leaf-only API omits.
  The collections report now labels its caller-provided hash and `get_hashed`
  as inferred model APIs rather than a recovered native lookup body.

## Required proof still missing

- Native clock receipts cover counts 1, 2, and 3 on the uncontended path and
  `u64::MAX` counter wraparound for `next`, `observe`, and `reserve(2)`.
  Reserve count zero and contended locking still lack original-code
  differential checks; reserve's zero panic is directly visible in C.
- The in-memory history backend now supplies a transitive parent-frontier DFS
  at `0x105e4f8b0` and an all-heads reachability wrapper at `0x105ebd3b8`;
  the Rust `history.rs` models those. Persistent SQLite reachability, DAG
  admission, and the complete epoch selection and I/O boundary around the
  new common-ancestor projection remain incomplete.
- File-tree deletion marker precedence, move/cycle conflict repair, and
  materialized path behavior before this module can describe a full checkout.
- As storage, replication, checkpoint, text, and client modules arrive, audit
  their central state changes against assembly argument flow, SQL side effects,
  and independently checked bytes. A simulated in-memory transition must be
  identified as such unless it matches the original transaction boundary.
- The replication outbox seal and acknowledgement have archive validation and
  multi-table transaction effects. The current Rust `OutboxState` models only
  their final, already-validated counter transitions, not validation or atomic
  persistence. Its acknowledgement method checks all subtractions before
  changing state; the original SQLite nonnegative checks and transaction
  supply the corresponding boundary. A prefix fixture cannot validate full
  pack parsing or network protocol compatibility.

Test-audit gate applied: no tests were added here. The native ID equality,
normalized-offset, and clock oracles in `analysis/design/oracle/` run SHA-pinned,
unpatched machine code and record raw inputs/outputs. The oracle owner has also
recorded a Rust comparison receipt. These cover selected leaf operations,
not larger history, storage, or replication behavior.

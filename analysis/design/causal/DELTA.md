# DeltaDB HistoryDelta operation stream

The Rust value model is `recovered/deltadb-core/src/delta.rs`. Its primary target is `Delta.app/Contents/MacOS/delta-app`, SHA-256 `50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`. All referenced `.c` files are generated pseudocode, not source. Original ARM64 assembly is retained at `history-delta-encoder-asm18/105d3ee3c.assembly.json`.

## Enum framing and tags

`HistoryDelta::encode_versioned` at `0x105d3ee3c` selects a native enum branch through a 23-entry little-endian jump table at image VA `0x1091d788e` (file offset `0x91d788e`). The native tag's sign bit is cleared for branches with it set; a nonnegative tag selects internal branch 18. The independent decoder at `0x105d3e06c` dispatches by versioned wire tag, and the Debug formatter at `0x1055ee7e8` identifies branch names. Internal branch 14 maps to wire tag 15, leaving wire tag 14 unused. The normal framing is MessagePack `[tag,payload]`. The legacy unit `CreateTimelineV0` has a bare unsigned scalar tag 0. Unknown variants retain the complete encoded MessagePack value.

| Wire tag | Native Debug name | Recovered payload shape |
| --- | --- | --- |
| 0 | CreateTimelineV0 | bare unsigned 0 |
| 1 | CreateScratchBuffer | `[str]` |
| 2 | ScratchBufferEdit | `[ScratchBufferId, EditTextDelta]` |
| 3 | CreateRegister | `[bin value]` |
| 4 | RegisterSet | `[RegisterId, bin value]` |
| 5 | CreateMap | `[]` |
| 6 | MapInsert | `[MapId, bin key, bin value]` |
| 7 | MapRemove | `[MapId, bin key]` |
| 8 | CreateWorktree | `[LocalRepositoryId, Option<GitHead>, RepositoryEntry sequence]`; nested payload retained |
| 9 | WorktreeUpdate | `[DeltaId, TreeDelta]`; nested TreeDelta retained |
| 10 | WorktreeReset | array3; nested fields retained |
| 11 | WorktreeSetHead | `[DeltaId, Option<String>, Option<String>]` |
| 12 | SetSerializedVersion | `[u32]` |
| 13 | CreateTimeline | `[u32, Option<TimelineForkMetadata>]`; nested payload retained |
| 15 | WorktreeSetMergeBase | `[DeltaId, LegacyMergeBase]`; nested payload retained |
| 16 | WorktreeSetRemoteBranch | `[DeltaId, GitRemoteBranch]`; nested payload retained |
| 17 | WorktreeSetMergeBaseV2 | `[DeltaId, LegacyMergeBase]`; nested payload retained |
| 18 | BufferSeal | `[ScratchBufferId, Range<BufferAnchor> sequence]`; nested ranges retained |
| 19 | MergeWorktree | array8: `DeltaId` worktree ID, `HistoryVersion` target parent, six nested fields |
| 20 | WorktreeCommit | `[DeltaId, bin20 CommitOid]` |
| 21 | WorktreeSetGitVersion | `[DeltaId, array<bin20 CommitOid>]` |
| 22 | WorktreeRefreshMergeBase | array3; nested fields retained |

The Rust enum represents the fully identified object and scalar fields directly. `EncodedValue` is a validated single MessagePack value used for nested codecs not established here. It preserves bytes for the named variants with unresolved internal payloads; it does not imply their nested semantics. The table's generic type names come from exact helper symbols in encoder calls or decoder calls, not from a guessed application model. Native array helper decoders accept surplus members and skip them; Rust mirrors that for the typed variants.

`CreateScratchBuffer`'s sole field is decoded as `Arc<str>` at `0x105d44664` and encoded through `rmp::write_str` at `0x105d3f464`. `ScratchBufferEdit` uses `ScratchBufferId` then `EditTextDelta` (`0x105d4482c`, encoder calls at `0x105d3f1e0/0x105d3f200`). Object operation arities and binary fields are proven by `0x105d4555c`, `0x105d458cc`, `0x105d45cec` and the encoder's case windows in the retained assembly. `CreateRegister` and `CreateMap` helper decoders are `0x105d44ddc` and `0x105d45824`. SetSerializedVersion decoder `0x105d3d998` reads one `u32` and skips later members; encoder case starts at `0x105d3f04c`. Worktree heads decode at `0x105d42238`; option strings encode as `[]` or `[str]` at `0x10620f514`. Commit and git-version decoder helpers `0x105d42638` and `0x105d42928` read respectively `[u8;20]` and `SmallVec<CommitOid>`. WorktreeUpdate's `TreeDelta` is identified at `0x105d43c80`.

## Object IDs and batch parent

`ScratchBufferId`, `RegisterId`, and `MapId` have distinct nominal types but the same folded encoder body `0x105d3c24c`: `[0,DeltaId]` or `[1,FieldId]`. Their separate decoders are `0x105d3cab8`, `0x105d3d3b4`, and `0x105d3c000`. `FieldId` native memory begins with a byte length followed by up to 15 bytes; its encoder `0x105dc89f8` writes a MessagePack bin value, and decoder `0x105dc87c8` rejects lengths 16 or greater. The Rust ID enums and checked `FieldId::new` recover wire/value behavior, not packed native layout.

`HistoryDeltaBatch::encode_versioned` at `0x105d3dec0` writes `[DeltaBatchId, nil, authored_parent: HistoryVersion, array<HistoryDelta>]`; decoder `0x105d3db08` ignores field 1 and skips future fields. The first batch ID is at native offset `+0x18`, authored parent at `+0x38`, and events have stride `0x110`. `HistoryDeltaBatch::causal_parent` at `0x105d7726c` scans event tags for the first non-sign-bit value. The encoder routes a nonnegative native enum tag to MergeWorktree, whose case starts at `0x105d3f804`. That case writes an eight-field payload: field 0 DeltaId at native `+0x30`, field 1 SmallVec<DeltaBatchId> at `+0x50`, then six nested values. Decoder `0x105d40344` normalizes field 1 through `HistoryVersion::from_ids`. The parent method clones the authored parent and unions this first merge event's field-1 target parent; without one, it borrows the authored parent. The no-match native return is independently executed in `../oracle/causal-parent-receipt.json`; the match branch has assembly/control-flow evidence but no independent original-machine differential fixture. Native batch validation at `../history/validate17/105d12b30.c` additionally restricts merge batches to a sole payload and compares authored parent with encoded target parent. This validation is not yet in the Rust batch type.

## Numeric acceptance and limits

The native `rmp::decode::read_int::<u64>` at `0x105d9faa8` accepts signed MessagePack integer markers `d0`–`d3` when the value is nonnegative. `DeltaId` timestamp decoding (`0x106202940`) and `LocalDeltaId` number decoding (`0x106204068`) invoke it. `codec::decode_nonnegative_int` mirrors this while `decode_uint` remains marker-strict for variant tags, which use `versioned::read_enum_variant` at `0x105d8d314`. Rust rejects negative signed values and u32 overflow for SetSerializedVersion. Writers continue to emit canonical shortest unsigned forms. Native accepts noncanonical unsigned scalar `cc 00` for the unit tag 0, which Rust also accepts.

The Rust package passes `env RUSTC_WRAPPER=/Users/meoyawn/.cargo/bin/kache cargo test --offline -p deltadb-core-recovered` (72 tests at this stage). Tests cover native-derived outer marker bytes, signed-positive decoder acceptance, merge parent selection, and unknown tag 14 retention. The remaining work is to recover nested worktree/text payload codecs, validate full batch invariants, and establish persistence-registry framing and byte-compatible storage. No app account, GUI, or database state was used as an oracle.

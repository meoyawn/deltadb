# Original-code oracles for recovered DeltaDB Rust

These experiments execute selected **original ARM64 instructions** copied from
`Delta.app/Contents/MacOS/delta-app` (SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`).
They do not launch Delta.app. The app file is only read. Each Python driver
hashes the whole source, checks code bytes against a separately retained Kuna
disassembly, compiles its small C harness, and saves machine inputs/results in
a JSON receipt. Copied instructions are unchanged. macOS `MAP_JIT` memory is
made writable for the copy and executable for the call.

Run on ARM64 macOS from the workspace root:

```sh
python3 tools/native_oracle_ids.py
python3 tools/native_oracle_text.py
python3 tools/native_oracle_clock.py
python3 tools/native_oracle_actor_codec.py
python3 tools/native_oracle_uuid_codec.py
python3 tools/native_oracle_checkpoint_phase.py
python3 tools/native_oracle_alias_clip.py
python3 tools/native_oracle_causal_parent.py
python3 tools/native_oracle_owner_entry.py
python3 tools/native_oracle_cycle_edge.py
python3 tools/native_oracle_delta_slice.py
python3 tools/native_oracle_map_values.py
python3 tools/native_oracle_inode_location.py
python3 tools/native_oracle_read_int.py
python3 tools/native_oracle_compare.py
```

| Original function | Address | Mach-O file offset | Bytes | Verification |
| --- | --- | ---: | ---: | --- |
| `ActorId::eq` | `0x1013c261c` | 20719132 | 104 | 5 ID pair inputs |
| `DeltaId::eq` | `0x10618dfa8` | 102293416 | 120 | 6 ID pair inputs |
| `text::normalized_offset` | `0x10618cb04` | 102288132 | 648 | 14 offset/text inputs |
| `Clock::next` | `0x10629d57c` | 103404924 | 144 | uncontended and u64 wrap |
| `Clock::observe` | `0x10629d60c` | 103405068 | 164 | older, equal, newer, u64 wrap |
| `Clock::reserve` | `0x10629d6b0` | 103405232 | 220 | counts 1, 2, 3 and u64 wrap |
| `ActorId::encode_versioned<Vec<u8>>` | `0x102fc12c4` | 50074308 | 808 | 4 tag/prefix byte fixtures |
| `Uuid::encode_versioned<Vec<u8>>` | `0x105e0367c` | 98580092 | 268 | 4 payload/prefix byte fixtures |
| `CheckpointPublicationPhase::from_sql` | `0x1062f694c` | 103770444 | 296 | 6 valid phase values |
| `alias_span::clip_at_range` | `0x10618d620` | 102290976 | 76 | 10 range/length edge cases |
| `HistoryDeltaBatch::causal_parent` | `0x105d7726c` | 98005612 | 376 | 3 no-match cases |
| `FileTreeEntry<DeltaId>::owner_entry` | `0x1006a28f8` | 6957304 | 548 | 8 deletion/owner cases |
| `CycleEdge::cmp` | `0x105c64bf8` | 96881656 | 416 | 7 rank/first-inode order cases |
| `<DeltaId as SliceOrd>::compare` | `0x100912498` | 9512088 | 200 | 7 length/counter/actor-tag cases |
| `MapValues::get` | `0x105d51e9c` | 97853084 | 356 | 7 inline/heap winner cases |
| `InodeLocation::cmp` | `0x105c63ca8` | 96877736 | 312 | 8 presence/rank/DeltaId cases |
| `rmp::decode::read_int::<u64>` | `0x105d9faa8` | 98171560 | 636 | 11 successful integer/consumption cases |

The exact code SHA-256, disassembly path, complete inputs, actual outputs and
harness SHA-256 are in [ID equality](id-eq-receipt.json),
[text offset](text-offset-receipt.json), [clock](clock-receipt.json), and
[ActorId codec](actor-codec-receipt.json),
[UUID codec](uuid-codec-receipt.json), and
[checkpoint phase](checkpoint-phase-receipt.json), and
[alias clipping](alias-clip-receipt.json), and
[causal parent](causal-parent-receipt.json), and
[file owner](owner-entry-receipt.json), and
[cycle edge ordering](cycle-edge-receipt.json), and
[DeltaId slice ordering](delta-slice-receipt.json), and
[map winner](map-values-receipt.json), and
[inode location priority](inode-location-receipt.json), and
[integer reader](read-int-receipt.json) receipts.
Raw disassembly and native command provenance are in `id-eq-asm-01/`,
`text-offset-asm-01/`, `clock-asm-01/`, `clock-reserve-asm-01/`, and
`actor-encode-asm-01/`, `uuid-encode-asm-01/`,
`checkpoint-phase-asm-01/`, and
`alias-clip-asm-01/`, `cycle-edge-asm-01/`, `delta-slice-asm-01/`, and
`map-values-asm-01/`, `inode-location-asm-01/`, and `read-int-asm-01/`. The causal-parent disassembly is reused from
`analysis/design/causal/batch-asm12/`; the file-owner disassembly from
`analysis/design/filesystem/query12-asm/`.

## Observed behavior

- ID equality receives pointers in `x0` and `x1`, returns boolean in `w0`.
  An `ActorId` starts with a one-byte tag, followed by a 16-byte UUID for tag
  1 or a 20-byte blob OID for tag 0. A `DeltaId` begins with an eight-byte
  little-endian counter and then an `ActorId`. The original code distinguishes
  counter, tag, and final payload bytes as recorded in the receipt. Both ID
  functions have only local branches and returns; their entire valid-input
  execution stays within the copied span. Only valid tags 0/1 were exercised.
- `normalized_offset` receives pointer/length/offset in `x0`/`x1`/`x2` and
  returns in `x0`. It subtracts the count of **complete** CRLF pairs within the
  first `min(offset, length)` bytes from the **original** offset. For
  `a\r\nb\r\n`, length 6 and requested offset 9, it returns 7. For requested
  offset 2 it returns 2, because the first CRLF is incomplete within that
  prefix. Cases cross 16-, 32-, 64-, and 128-byte scan boundaries. Its code
  has no external calls or PC-relative data and all branches remain local.
- Clock methods receive a pointer to a shared state pointer in `x0`. The
  observed state has lock byte at inner offset 16, counter at offset 24,
  `ActorId` tag at offset 32. `next` and `reserve` return a 32-byte `DeltaId`
  through ARM64 indirect return register `x8`; `observe` receives a pointer
  to observed counter in `x1`. From counter 41, `next` returns 41 and leaves
  42. `observe(9)` leaves 42, `observe(42)` leaves 43, and `observe(100)`
  leaves 101. From counter 41, `reserve(1/2/3)` returns 41/42/43 and leaves
  42/43/44 respectively: it returns the last reserved ID and advances the
  counter by the count. At `u64::MAX`, `next` returns `MAX` and leaves zero;
  observing `MAX` from 41 leaves zero; reserving two from `MAX` returns zero
  and leaves one. The lock byte returns to zero each time.
- ActorId versioned encoding appends MessagePack `[tag, bin payload]`.
  Tag 0 emits `92 00 c4 14` followed by 20 bytes; tag 1 emits
  `92 01 c4 10` followed by 16 bytes. Existing output bytes are preserved.
  Four exact encoded outputs are in the codec receipt.
- UUID versioned encoding appends MessagePack `c4 10` and the 16 raw UUID
  bytes. Four native outputs include an existing output prefix and one case
  filling the preallocated Vec exactly; they match recovered `encode_bin`.
- Checkpoint publication phase decoding receives SQL integer in `x0` and an
  indirect Result output pointer in `x8`. Values 0 through 5 return success
  tag byte 0 and a matching phase byte at output offset one. This confirms
  the valid phase domain and numeric representation; invalid values take an
  external formatting call and were not executed.
- Alias span clipping receives start, first boundary, end tag, second boundary
  in `x0`..`x3`, plus an in/out length pointer in `x4`; boolean returns in
  `w0`. If the first boundary is ahead of start, it clips length to that
  distance and returns false. Otherwise a nonfinite end returns true without
  clipping; a finite end at or before start returns false unchanged; and a
  later finite end clips length and returns true. The original 76-byte leaf
  has only local branches. Ten vectors cover each branch and zero length.
- `HistoryDeltaBatch::causal_parent` receives a batch pointer and returns
  through `x8`. For no events or one/two events whose leading tag has its sign
  bit set, it returns a borrowed base-parent reference at batch offset `0x38`.
  Its match path clones/sorts/allocates and is not exercised.
- File owner lookup scans 0x58-byte owner records for the first active
  entry. An active deletion marker at the first position returns no owner,
  even if a later active live owner exists. An inactive first deletion is
  skipped and a second active live record is returned. With a first live
  owner (tag 0, counter 100) and later deletion marker (tag 2), a later
  counter 50 preserves the live owner, while a later counter 200 selects
  the deletion marker and returns no owner. Equal counters of 100 select
  the later deletion tag 2 over live tag 0. Eight original-code vectors
  cover these branches. Fully equal-key comparisons reach an external memcmp and
  are not covered.
- `CycleEdge::cmp` compares rank at offset `0xc0` in ascending order. When
  ranks tie, its first-inode counter and actor tag comparisons are reversed.
  Seven native cases found this mixed direction, correcting an earlier
  blanket-reversal reading of the pseudocode. The recovered Rust comparator
  now agrees for these early branches. Name and second-inode ties reach
  external `memcmp` and were not executed.
- `<DeltaId as SliceOrd>::compare` compares slice lengths when one is empty,
  then each 32-byte ID in timestamp/actor-tag order. Seven unchanged-code
  vectors cover these early branches. Equal counters and tags call external
  `memcmp` for actor payloads, so those branches were not executed.
- `MapValues::get` returns the entry with the greatest DeltaId. Seven cases
  exercise an inline single value, spilled vectors of two or three values,
  timestamp priority, and actor-tag tie breaking. The returned pointer was
  checked against exact record positions. Equal timestamp and tag would call
  external `memcmp`, and an empty vector takes a panic path; neither ran.
- `InodeLocation::cmp` treats tag-2 parents as absent and gives them effective
  rank zero even when their stored rank bytes are nonzero. With equal rank,
  present outranks absent. Present-location ties compare the location DeltaId
  counter and actor tag. Eight native cases exercise these decisions; equal
  DeltaIds would call external `memcmp` and are excluded.
- `read_int::<u64>` accepts the unsigned MessagePack families and nonnegative
  signed `d0`–`d3` payloads. Eleven native cases validate decoded values,
  success tag `0xff`, source pointer advance, and remaining length, including
  `u64::MAX` and `i64::MAX`. Each input includes a trailing sentinel byte.
  Error outcomes (negative signed values, truncated input, other markers)
  were not exercised in this oracle.

`tools/native_oracle_compare.py` builds the `deltadb-core-recovered` package
through Cargo's configured kache wrapper, compiles a small Rust program through
kache against that package, and uses the observed original-code receipts as
fixtures. [Its receipt](rust-compare-receipt.json) records Rust source hashes
and **116 passing comparisons** for ID equality and slice ordering, text offsets, clock behavior,
ActorId and UUID encoding, integer decoding, checkpoint phase decoding, alias clipping, the causal
parent no-match path, file-owner selection, cycle-edge and inode-location ordering, and map winner
selection. The generated Rust program is retained at
`rust_compare.rs` for review.

## Limits

Clock code includes calls and branches to other original code for lock
contention, unlock failure, and `reserve(0)` panic. The harness initializes
the lock to zero, runs one thread, passes positive reservation counts, and
never enters those paths. Thus the clock result is **path-limited original-code
evidence**, not a concurrency proof. The harness creates the inner state by
the memory offsets seen in assembly; it does not reconstruct the full `Arc`
ownership model. ID equality and text offset are complete copied functions
for their exercised valid inputs. These oracles test isolated mechanisms;
they cannot establish DeltaDB storage, history, or replication behavior.

The ActorId and UUID encoders contain allocation calls for Vec growth. Their
harnesses use capacity 64 so those branches are not taken; growth behavior
and allocation failure are not covered.

The causal-parent oracle runs only the no-match path through externally
provided batch/event memory. The recovered Rust helper matches those three
paths; allocation and dependency union remain established by static tracing.
The owner-entry oracle likewise runs only branches that return before the
external memcmp, or compare unequal counters or distinct claim tags before
that call. All eight owner vectors now agree with the recovered Rust API.
The cycle-edge oracle likewise covers only rank and first-inode fields that
return before its three external `memcmp` calls.
The DeltaId slice oracle covers only empty-side or differing first timestamp
or actor tag; equal prefix elements take its external `memcmp` path.
The MapValues oracle uses valid tagged IDs and prefilled SmallVec memory. It
does not test empty/panic, duplicate-ID ties, or `memcmp` payload paths.
The InodeLocation oracle avoids equal ID/name paths that reach `memcmp`.
The integer-reader oracle uses only successful local branches. Its two ADRP
references occur on error paths and are never entered.

The expected column in receipts records our independently stated contract.
The `actual` column is the original machine-code result. The verification
value is the latter, especially where it disambiguates field boundaries,
CRLF prefixes and the return value of `reserve`.

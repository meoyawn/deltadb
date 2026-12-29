# DeltaDB local client flow: observed mechanisms and Rust translation

Target: `Delta.app/Contents/MacOS/delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
The C files below are Kuna 1.906 pseudocode, not recovered original source.
Their raw JSON, command lines, hashes and errors are in the adjacent receipt
files. All addresses are arm64 virtual addresses in this target.

The handwritten value-level Rust implementation is
[`recovered/deltadb-core/src/client.rs`](../../../recovered/deltadb-core/src/client.rs).
It implements the observed local ID/version-stamp and reload-flag transitions.
It is a partial client reconstruction, not a functioning DeltaDB client.

## Local edit to timeline

| Original function | Evidence | Rust behavior recovered |
| --- | --- | --- |
| `ReplicaContext::next_delta_id` `0x1062866b0` | [`context01/1062866b0.c`](context01/1062866b0.c) calls stamp first, then locks the clock, copies the 32-byte DeltaId and increments its first u64 | `LocalDeltaRecorder::next_delta_id` calls `stamp_serialized_version_if_needed`, then `Clock::next` |
| `ReplicaContext::stamp_serialized_version_if_needed` `0x106287e50` | [`write01/106287e50.c`](write01/106287e50.c) compares the timeline's target schema version at `+0x4a0` with recorded maximum at `+0x290`; only when target is greater, gets one clock ID, copies the 32-byte-ID `HistoryVersion`, constructs a 0x110-byte delta with tag `0x800000000000000c` and u32 version, calls `Timeline::record_delta`, then wakes sync | `SerializedVersionStamp`, `LocalDeltaRecorder::stamp_serialized_version_if_needed` |
| `Timeline::record_delta` `0x106116e70` | [`timeline01/106116e70.c`](timeline01/106116e70.c) scans delta tags; tag 12 reads version at payload `+8` and raises the recorded maximum; calls `HistoryVersion::observe` for the batch and its causal parent, updates in-memory timeline state, emits a change | Rust updates maximum, observes a single-event batch and stores the pending stamp. General multi-event record and merge remain outside this slice |
| `ReplicaContext::record_delta` `0x106286618` | [`context01/106286618.c`](context01/106286618.c) delegates to `Timeline::record_delta` and calls `Timeline::wake_sync` | Stamp path models one record followed by one wake |
| `Timeline::wake_sync` `0x106117ce0` | [`timeline01/106117ce0.c`](timeline01/106117ce0.c); original instructions [`wakeasm01/106117ce0.assembly.json`](wakeasm01/106117ce0.assembly.json) at `0x106117cfc` ADDS, `0x106117d00` STR, `0x106117d04` B.CS | Rust increments `wake_generation`, then checks overflow |

**Derived ordering:** if the target serialized version is newer than the
timeline's recorded maximum, the next edit consumes two consecutive local IDs:
one for `SetSerializedVersion`, then one returned to the edit. If the maximum
is current, only the edit ID is consumed. The version event's authored parent
is the timeline version before the event; the event advances the in-memory
causal frontier. This follows the direct call order above, not a product-doc
assumption.

`Timeline::record_delta` contains an additional unsaved-batch coalescing path.
At [`timeline01/106116e70.c`](timeline01/106116e70.c) near its final third,
the code checks predecessor identity, consecutive payload IDs, parent equality
and encoded-size sum `<= 0x40000` before appending payloads. Some prerequisites
depend on observer and unsaved-batch state not yet resolved, so no general
coalescing algorithm is claimed or implemented here.

## Local save crossing into storage

The queued write callback of `Client::save_deltas` at
[`write01/106280c1c.c`](write01/106280c1c.c) calls `load_history`, then updates
its `StoredHistory` root through `0x1062d5da4`. That update callback calls
`Client::insert_history_deltas` `0x10610c36c`, invokes a virtual storage
operation, and calls `StoredHistory::local_checkpoint_is_due` on its success
path; see [`write01/1062d5da4.c`](write01/1062d5da4.c). The write reaches
`TransactionalStorage::enqueue_write` at `0x1062c5e88`, which sends queued
work to the storage worker. The worker body at
[`worker01/105ff00a8.c`](worker01/105ff00a8.c) invokes a backend transaction
through a vtable, then on success publishes its storage invalidation journal
and calls `StorageTransaction::complete_commit`; on error it calls
`StorageTransactionContext::rollback`. The storage subsystem separately
confirmed that the SQLite backend implementation at `0x100820254` directly
calls `RusqliteConnection::transact` `0x105e67694`, which issues `BEGIN` or
`BEGIN IMMEDIATE`, invokes the callback, and issues `COMMIT` on success or
`ROLLBACK` on failure; its guard at `0x105e701fc` also rolls back on drop.
Thus the worker's success-only journal publication and `complete_commit`
follow the SQLite commit on that backend. See the storage report and
[`query05/100820254.c`](../storage/query05/100820254.c) for the backend
edge. Crash-point recovery still needs separate evidence. These save-stage methods are
documented as a boundary rather than modeled as a falsely complete transaction
in `client.rs`.

Inside `Client::insert_history_deltas`, [`context01/10610c36c.c`](context01/10610c36c.c)
collects the tracked timeline IDs before calling
`StoredHistory::insert_deltas_on_timeline`. On success it reads the post-insert
`HistoryDag::timeline_infos` and filters them through `gained_timelines` for
its return value. An insertion error returns without that gained-timeline
set. This places timeline discovery inside the same queued storage callback
as the history insertion; publication of that result to live clients happens
later and remains outside the translated slice.

The read/apply side rejects an authored-parent mismatch before replay:
[`context01/106123310.c`](context01/106123310.c) compares 32-byte IDs of the
batch's authored parent to the replay parent and returns an error when they
differ. Its payload timestamp range begins at `last_timestamp - (count - 1)`;
the code checks underflow. The history subsystem owns the Rust replay model.

The async `Timeline::sync_loop` body at `0x106008f6c` is 27,048 bytes and
exceeded Kuna's 90-second per-function budget; the failed attempt and exact
error are preserved in [`sync_loop01/functions.receipt.json`](sync_loop01/functions.receipt.json)
and [`sync_loop01/functions.json`](sync_loop01/functions.json). Consequently,
this report establishes the two sides of the local save boundary from named
functions and the queued write callback, but does not claim every wake,
retry, or scheduling transition between them.

## Reload invalidation

`ReloadState` is read through ArcSwap and updated through RCU. The Rust
`ReloadFlags` reproduces membership and first-insertion decisions, using a
plain `HashSet` rather than the original concurrent container:

| Original address | Observed behavior | Rust method |
| --- | --- | --- |
| `0x10610feb0` | Full history reload checks a 16-byte history key in one set | `history_requires_full_reload` |
| `0x10610cd74` | History requires reload when it has a full flag or any matching per-timeline flag | `history_requires_reload` |
| `0x10610df84` | Timeline requires reload when its history has a full flag or its composite key is present | `timeline_requires_reload` |
| `0x10610fff4` | Insert history flag; only a new insertion sends watch notification and requests history sync | `note_history_requires_reload` returns first-insertion bool |
| `0x106110a38` | Insert composite history/timeline flag; only a new insertion sends watch notification, requests sync and calls `notify_history_remote_advanced` | `note_timeline_requires_reload` returns first-insertion bool |
| `0x10610d7e4` -> RCU closure `0x105fbfbc8` | Clear one full-history flag and every timeline flag whose key has that history prefix | `clear_history_reload_state` |
| `0x10610e0f8` -> RCU closure `0x105fc00e8` | Clear one full-history flag and one exact history/timeline flag; sibling timeline flags remain | `clear_timeline_reload_state` |
| `0x106113704` | Separately tracked first-report claim removes a history key once, returning whether found | Not yet implemented; ownership/population of that set is unresolved |

The insertion/query source files are in [`reload01/`](reload01/); clear call
sites are in [`clear01/`](clear01/) and their RCU closures are in
[`clear_rcu01/`](clear_rcu01/). The latter reveal a subtle asymmetry: a
timeline clear also removes the encompassing full-history flag but leaves
unrelated timeline flags. The 16-byte `HistoryId`
representation and 16+32-byte composite key are observed in compares/copies;
whether that ID is semantically a UUID is not established here. Boolean
returns from the `note_*` Rust methods expose the call site's notification
decision. Sending watch updates, requesting sync and the RCU ownership rules
are outside this value-level model.

## Verification and limits

`cargo test --offline -p deltadb-core-recovered` passed all 31 core tests in
the shared checkout after `client.rs` and `schema.rs` were present, including
three client tests. The tests protect ID consumption/order, reload flag
subsumption and scoped clearing, with expected behavior derived from the
original call flow, not
from the implementation under test. They are not a machine-code differential
oracle. Rust builds use the workspace kache wrapper.

The original `wake_sync` stores a wrapped zero and branches to a trap on u64
overflow. Rust preserves the store-then-check order but panics and can unwind;
whether the original trap aborts or is caught by an outer runtime has not been
proved. The true binary payload encoder, general event layout, transaction
commit/recovery, multi-event coalescing, full sync-state clearing and remote apply
sequence remain unresolved. No public implementation source was used or
claimed; all behavior here derives from the pinned executable.

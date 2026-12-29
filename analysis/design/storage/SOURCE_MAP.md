# Storage Rust-to-binary map

Every path below is relative to this file. The Rust file is [`storage.rs`](../../../recovered/deltadb-core/src/storage.rs). Native C is generated pseudocode, not original source; `assembly01/*.assembly.json` is preserved ARM64 from the same input. Input and tool hashes, exact invocation, and raw JSON hash are in each `query*/functions.receipt.json`.

| Reconstructed Rust | Native address and retained evidence | Binary SQL file offset |
| --- | --- | --- |
| `NodeIdCursors` | `0x1062cddc4` [`alloc_boxed`](query04/1062cddc4.c) | — |
| `CachedRefcount::ensure` | `0x1062f9270` [`ensure_rc`](query01/1062f9270.c); backend `0x1007e77c4` [`get_node_reference_count`](query01/1007e77c4.c) | `SELECT_NODE_REFCOUNT` `0x7785ebb` |
| `clone_storage_reference`, `drop_storage_reference` | `0x1002daf38` [`StorageNode::clone`](query09/1002daf38.c); `0x1002db28c` [`StorageNode::drop`](query09/1002db28c.c); `0x1062cc4d0` [defer flag scope](query07/1062cc4d0.c) | Dirty-node commit below |
| `reassemble_node_data` | `0x1007deb88` [`load_node_data`](query08/1007deb88.c) | `SELECT_NODE_DATA` `0x77840eb`; `SELECT_OVERFLOW` `0x7777552` |
| Read-side root and max-ID constants | `0x1007df228` [`load_root_data`](query08/1007df228.c); `0x1007df714` [`get_max_node_id`](query08/1007df714.c) | `SELECT_ROOT_DATA` `0x778412b`; `SELECT_MAX_NODE_ID` `0x778415b` |
| `transact` | `0x100820254` [backend wrapper](query05/100820254.c) → `0x105e67694` [connection](query05/105e67694.c); guard `0x105e701fc` [drop](query06/105e701fc.c) | `BEGIN` `0x91f2212`; `BEGIN IMMEDIATE` `0x91f2217`; `COMMIT` `0x91f222b`; `ROLLBACK` `0x91fbb08` |
| `write_node_overflow_chunks` | `0x10078a73c` [C](query01/10078a73c.c), [ARM64](assembly01/10078a73c.assembly.json) | `INSERT_OVERFLOW` `0x7777504` |
| `insert_node` | `0x1007f7ba4` [C](query01/1007f7ba4.c), [ARM64](assembly01/1007f7ba4.assembly.json) | `INSERT_NODE` `0x778768c`; `INSERT_RECLAMATION` `0x7777a16` |
| `update_node_refcount`, `transition_reclamation_queue` | `0x1007f48b0` [C](query01/1007f48b0.c), [ARM64](assembly01/1007f48b0.assembly.json); new count is `x3`, previous count `x2` | `UPDATE_NODE_REFCOUNT` `0x778bd69`; queue insert `0x7777a16`; queue delete `0x7777a57` |
| `replace_node_data` | `0x10081e67c` [C](query02/10081e67c.c), chunk writer `0x10078a73c` | `DELETE_OVERFLOW` `0x777773b`; `UPDATE_NODE_DATA` `0x778c1ce`; queue edge as above |
| `delete_node` | `0x1007f5e20` [C](query01/1007f5e20.c), [ARM64](assembly01/1007f5e20.assembly.json) | `DELETE_NODE` `0x7787510`; overflow delete `0x777773b`; queue delete `0x7777a57` |
| `upsert_root`, `delete_root` | `0x1007dd008` [upsert](query01/1007dd008.c); `0x1007dcd68` [delete](query02/1007dcd68.c) | `UPDATE_ROOT` `0x778313d`; `UPDATE_ROOT_SAVED` `0x77831aa`; `INSERT_ROOT` `0x778316d`; `DELETE_ROOT` `0x778311f` |
| `commit_node_change` | `0x1062f9a24` [`StorageTransaction::commit`](query01/1062f9a24.c), [ARM64](assembly01/1062f9a24.assembly.json) | Backend dispatch calls above |
| `get_unreferenced_node_ids` | `0x1007ebc18` [C](query01/1007ebc18.c) | `SELECT_RECLAMATION_IDS` `0x7786102` |
| `get_unreferenced_node_count` | `0x1007f3dd8` [C](query02/1007f3dd8.c) | `SELECT_RECLAMATION_COUNT` `0x77872c4` |
| `sqlite.rs::reclaim_node_slice`, count-bounded node phase; typed callbacks remain external | `0x10018de7c` [count-bounded janitor](query07/10018de7c.c); `0x101cfee1c` [deadline variant](query07/101cfee1c.c); `0x1062f7268` [unload callback](query02/1062f7268.c) | Queue IDs `0x7786102`; node/overflow read `0x77840eb`/`0x7777552`; backend deletion above |
| Type-specific recursive release, deliberately partial | Registry `+0x30` [`registration-candidates.json`](../schema/registration-candidates.json); `0x1063428b8` [Rope BTree destructor](query11/1063428b8.c); `0x10633ee18` [parent BTree destructor](query11/10633ee18.c); `0x10634081c` [fragment BTree destructor](query11/10634081c.c) | Child `StorageNode::drop` as above |
| Storage-level COW boundary, deliberately partial | `0x1002e5980` [`StorageNode::make_mut`](query09/1002e5980.c); `0x1062f84a0` [`ensure_loaded`](query10/1062f84a0.c); `0x1062cddc4` [`alloc_boxed`](query04/1062cddc4.c) | Dirty-node commit below |

The schema evidence is in `analysis/resources/sql/` (see `REPORT.md`). These SQL statements are byte-exact strings from this binary, but the surrounding Rust types and `SqlExecutor`/`SqlIntegerQuery` interfaces are hand-authored adapters, not recovered declarations.

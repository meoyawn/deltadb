//! Hand-reconstructed node/root persistence from Delta.app ARM64, not original source.
//! The caller owns the SQLite connection and transaction; the registry owns serialization.

/// Observed at 0x10078a73c: each primary or overflow data cell holds at most 1,000,000 bytes.
pub const NODE_CHUNK_BYTES: usize = 1_000_000;

// Byte-exact SQL from the binary. Comment addresses name the executing function and string offset.
pub const INSERT_OVERFLOW: &str =
    "INSERT INTO node_overflow_chunks (node_id, chunk_index, data) VALUES (?, ?, ?)"; // 0x10078a73c; file 0x7777504
pub const DELETE_OVERFLOW: &str = "DELETE FROM node_overflow_chunks\n             INDEXED BY node_overflow_chunks_by_node_id\n             WHERE node_id = ?"; // 0x1007f5e20; file 0x777773b
pub const INSERT_RECLAMATION: &str =
    "INSERT OR IGNORE INTO node_reclamation_queue (node_id) VALUES (?)"; // 0x1007f48b0; file 0x7777a16
pub const DELETE_RECLAMATION: &str = "DELETE FROM node_reclamation_queue WHERE node_id = ?"; // 0x1007f48b0; file 0x7777a57
pub const INSERT_NODE: &str =
    "INSERT INTO nodes (id, refcount, type, data, chunk_count) VALUES (?, ?, ?, ?, ?)"; // 0x1007f7ba4; file 0x778768c
pub const UPDATE_NODE_REFCOUNT: &str = "UPDATE nodes SET refcount = ? WHERE id = ?"; // 0x1007f48b0; file 0x778bd69
pub const UPDATE_NODE_DATA: &str =
    "UPDATE nodes SET refcount = ?, data = ?, chunk_count = ? WHERE id = ?"; // 0x10081e67c; file 0x778c1ce
pub const DELETE_NODE: &str = "DELETE FROM nodes WHERE id = ?"; // 0x1007f5e20; file 0x7787510
pub const SELECT_NODE_REFCOUNT: &str = "SELECT refcount FROM nodes WHERE id = ?"; // 0x1007e77c4; file 0x7785ebb
pub const SELECT_NODE_DATA: &str =
    "SELECT type, data, refcount, chunk_count FROM nodes WHERE id = ?"; // 0x1007deb88; file 0x77840eb
pub const SELECT_OVERFLOW: &str =
    "SELECT data FROM node_overflow_chunks WHERE node_id = ? ORDER BY chunk_index"; // 0x1007deb88; file 0x7777552
pub const SELECT_ROOT_DATA: &str = "SELECT type, data, saved FROM roots WHERE id = ?"; // 0x1007df228; file 0x778412b
pub const SELECT_MAX_NODE_ID: &str = "SELECT MAX(id) as max_id FROM nodes"; // 0x1007df714; file 0x778415b
pub const SELECT_RECLAMATION_IDS: &str = "SELECT queue.node_id\n             FROM node_reclamation_queue AS queue\n             CROSS JOIN nodes ON nodes.id = queue.node_id\n             WHERE nodes.refcount = 0\n             ORDER BY queue.node_id\n             LIMIT ?"; // 0x1007ebc18; file 0x7786102
pub const SELECT_RECLAMATION_COUNT: &str = "SELECT COUNT(*) AS count\n             FROM node_reclamation_queue AS queue\n             JOIN nodes ON nodes.id = queue.node_id\n             WHERE nodes.refcount = 0"; // 0x1007f3dd8; file 0x77872c4
pub const UPDATE_ROOT: &str = "UPDATE roots SET type = ?, data = ? WHERE id = ?"; // 0x1007dd008; file 0x778313d
pub const UPDATE_ROOT_SAVED: &str = "UPDATE roots SET saved = ? WHERE id = ? AND saved != ?"; // 0x1007dd008; file 0x77831aa
pub const INSERT_ROOT: &str = "INSERT INTO roots (id, type, data, saved) VALUES (?, ?, ?, ?)"; // 0x1007dd008; file 0x778316d
pub const DELETE_ROOT: &str = "DELETE FROM roots WHERE id = ?"; // 0x1007dcd68; file 0x778311f
pub const BEGIN: &str = "BEGIN"; // 0x105e67694; file 0x91f2212
pub const BEGIN_IMMEDIATE: &str = "BEGIN IMMEDIATE"; // 0x105e67694; file 0x91f2217
pub const COMMIT: &str = "COMMIT"; // 0x105e67694; file 0x91f222b
pub const ROLLBACK: &str = "ROLLBACK"; // 0x105e67694 and guard 0x105e701fc; file 0x91fbb08

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct NodeId(pub i64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct RootId(pub [u8; 16]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SqlValue<'a> {
    Integer(i64),
    Text(&'a str),
    Blob(&'a [u8]),
}

/// Execute reports SQLite's affected-row count; it is used by root upsert.
pub trait SqlExecutor {
    type Error;
    fn execute(&mut self, sql: &'static str, values: &[SqlValue<'_>]) -> Result<u64, Self::Error>;
}

/// Read side of the two observed reclamation queries. The concrete SQLite
/// binding must return the first column of each row as a signed 64-bit value.
pub trait SqlIntegerQuery {
    type Error;
    fn query_integer_column(
        &mut self,
        sql: &'static str,
        values: &[SqlValue<'_>],
    ) -> Result<Vec<i64>, Self::Error>;
}

/// 0x1007ebc18: fetch queued zero-count node IDs in ascending ID order.
/// The native implementation saturates the usize limit to SQLite's i64 bound.
pub fn get_unreferenced_node_ids<Q: SqlIntegerQuery>(
    query: &mut Q,
    limit: usize,
) -> Result<Vec<NodeId>, Q::Error> {
    let limit = limit.min(i64::MAX as usize) as i64;
    query
        .query_integer_column(SELECT_RECLAMATION_IDS, &[SqlValue::Integer(limit)])
        .map(|rows| rows.into_iter().map(NodeId).collect())
}

/// 0x1007f3dd8: count only queue entries that still join a zero-count node.
/// The native query expects exactly one row and reads its `count` column.
pub fn get_unreferenced_node_count<Q: SqlIntegerQuery>(query: &mut Q) -> Result<i64, Q::Error> {
    let rows = query.query_integer_column(SELECT_RECLAMATION_COUNT, &[])?;
    Ok(rows.into_iter().next().expect("COUNT(*) returns one row"))
}

/// The original connection chooses between these BEGIN statements after
/// checking whether the underlying SQLite connection is read-only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BeginMode {
    Deferred,
    Immediate,
}

struct SqlRollbackGuard<'a, E: SqlExecutor> {
    sql: &'a mut E,
    active: bool,
}

impl<E: SqlExecutor> Drop for SqlRollbackGuard<'_, E> {
    fn drop(&mut self) {
        if self.active {
            let _ = self.sql.execute(ROLLBACK, &[]);
        }
    }
}

/// 0x105e67694 and 0x105e701fc: begin, run callback, commit on success,
/// best-effort rollback on callback/commit failure or unwind. This leaf
/// translation accepts the already-determined begin mode. The original also
/// rejects nested transactions; that connection-level guard is not modeled.
pub fn transact<E: SqlExecutor, T>(
    sql: &mut E,
    mode: BeginMode,
    callback: impl FnOnce(&mut E) -> Result<T, E::Error>,
) -> Result<T, E::Error> {
    let begin = match mode {
        BeginMode::Deferred => BEGIN,
        BeginMode::Immediate => BEGIN_IMMEDIATE,
    };
    sql.execute(begin, &[])?;
    let mut guard = SqlRollbackGuard { sql, active: true };
    let value = match callback(&mut *guard.sql) {
        Ok(value) => value,
        Err(error) => {
            let _ = guard.sql.execute(ROLLBACK, &[]);
            guard.active = false;
            return Err(error);
        }
    };
    match guard.sql.execute(COMMIT, &[]) {
        Ok(_) => {
            guard.active = false;
            Ok(value)
        }
        Err(error) => {
            let _ = guard.sql.execute(ROLLBACK, &[]);
            guard.active = false;
            Err(error)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SerializedNode<'a> {
    pub id: NodeId,
    pub refcount: u32,
    /// Opaque persisted registry key; no Rust type-name derivation is assumed.
    pub type_key: &'a str,
    pub data: &'a [u8],
}

#[derive(Clone, Copy, Debug)]
pub struct SerializedRoot<'a> {
    pub id: RootId,
    pub type_key: &'a str,
    pub data: &'a [u8],
    pub saved: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChunkCountMismatch {
    pub expected: i64,
    pub actual: usize,
}

/// 0x1007deb88: the reader loads the primary blob, then ordered overflow rows
/// when chunk_count > 1, and checks the number of pieces including the head.
/// This reconstructs only blob assembly; row decoding and registry dispatch
/// remain at the caller boundary.
pub fn reassemble_node_data<'a>(
    head: &[u8],
    chunk_count: i64,
    overflow_in_index_order: impl IntoIterator<Item = &'a [u8]>,
) -> Result<Vec<u8>, ChunkCountMismatch> {
    let mut data = head.to_vec();
    if chunk_count <= 1 {
        return Ok(data);
    }
    let mut actual = 1_usize;
    for chunk in overflow_in_index_order {
        data.extend_from_slice(chunk);
        actual += 1;
    }
    if i64::try_from(actual).ok() != Some(chunk_count) {
        return Err(ChunkCountMismatch {
            expected: chunk_count,
            actual,
        });
    }
    Ok(data)
}

/// 0x10078a73c: head stays in nodes.data; overflow rows are zero-indexed.
pub fn write_node_overflow_chunks<'a, E: SqlExecutor>(
    sql: &mut E,
    id: NodeId,
    data: &'a [u8],
) -> Result<(&'a [u8], i64), E::Error> {
    let (head, tail) = data.split_at(data.len().min(NODE_CHUNK_BYTES));
    let mut chunk_count = 1_i64;
    for (index, chunk) in tail.chunks(NODE_CHUNK_BYTES).enumerate() {
        sql.execute(
            INSERT_OVERFLOW,
            &[
                SqlValue::Integer(id.0),
                SqlValue::Integer(index as i64),
                SqlValue::Blob(chunk),
            ],
        )?;
        chunk_count += 1;
    }
    Ok((head, chunk_count))
}

/// 0x1007f7ba4: overflow rows precede INSERT; a zero count queues reclamation.
pub fn insert_node<E: SqlExecutor>(sql: &mut E, node: SerializedNode<'_>) -> Result<(), E::Error> {
    let (head, chunk_count) = write_node_overflow_chunks(sql, node.id, node.data)?;
    sql.execute(
        INSERT_NODE,
        &[
            SqlValue::Integer(node.id.0),
            SqlValue::Integer(i64::from(node.refcount)),
            SqlValue::Text(node.type_key),
            SqlValue::Blob(head),
            SqlValue::Integer(chunk_count),
        ],
    )?;
    if node.refcount == 0 {
        sql.execute(INSERT_RECLAMATION, &[SqlValue::Integer(node.id.0)])?;
    }
    Ok(())
}

/// 0x1007f48b0: previous count selects queue transition, but SQL binds new count.
pub fn update_node_refcount<E: SqlExecutor>(
    sql: &mut E,
    id: NodeId,
    previous: u32,
    new: u32,
) -> Result<(), E::Error> {
    sql.execute(
        UPDATE_NODE_REFCOUNT,
        &[SqlValue::Integer(i64::from(new)), SqlValue::Integer(id.0)],
    )?;
    transition_reclamation_queue(sql, id, previous, new)
}

/// 0x10081e67c: delete old overflow, write new overflow, update row and queue.
pub fn replace_node_data<E: SqlExecutor>(
    sql: &mut E,
    id: NodeId,
    previous_refcount: u32,
    new_refcount: u32,
    data: &[u8],
) -> Result<(), E::Error> {
    sql.execute(DELETE_OVERFLOW, &[SqlValue::Integer(id.0)])?;
    let (head, chunk_count) = write_node_overflow_chunks(sql, id, data)?;
    sql.execute(
        UPDATE_NODE_DATA,
        &[
            SqlValue::Integer(i64::from(new_refcount)),
            SqlValue::Blob(head),
            SqlValue::Integer(chunk_count),
            SqlValue::Integer(id.0),
        ],
    )?;
    transition_reclamation_queue(sql, id, previous_refcount, new_refcount)
}

fn transition_reclamation_queue<E: SqlExecutor>(
    sql: &mut E,
    id: NodeId,
    previous: u32,
    new: u32,
) -> Result<(), E::Error> {
    if new == 0 {
        sql.execute(INSERT_RECLAMATION, &[SqlValue::Integer(id.0)])?;
    } else if previous == 0 {
        sql.execute(DELETE_RECLAMATION, &[SqlValue::Integer(id.0)])?;
    }
    Ok(())
}

/// 0x1007f5e20: remove primary row, overflow rows, then reclamation entry.
pub fn delete_node<E: SqlExecutor>(sql: &mut E, id: NodeId) -> Result<(), E::Error> {
    sql.execute(DELETE_NODE, &[SqlValue::Integer(id.0)])?;
    sql.execute(DELETE_OVERFLOW, &[SqlValue::Integer(id.0)])?;
    sql.execute(DELETE_RECLAMATION, &[SqlValue::Integer(id.0)])?;
    Ok(())
}

/// 0x1007dd008: UPDATE first, conditional saved UPDATE or INSERT second.
pub fn upsert_root<E: SqlExecutor>(sql: &mut E, root: SerializedRoot<'_>) -> Result<(), E::Error> {
    let updated = sql.execute(
        UPDATE_ROOT,
        &[
            SqlValue::Text(root.type_key),
            SqlValue::Blob(root.data),
            SqlValue::Blob(&root.id.0),
        ],
    )?;
    let saved = SqlValue::Integer(i64::from(root.saved));
    if updated == 0 {
        sql.execute(
            INSERT_ROOT,
            &[
                SqlValue::Blob(&root.id.0),
                SqlValue::Text(root.type_key),
                SqlValue::Blob(root.data),
                saved,
            ],
        )?;
    } else {
        sql.execute(
            UPDATE_ROOT_SAVED,
            &[saved, SqlValue::Blob(&root.id.0), saved],
        )?;
    }
    Ok(())
}

/// 0x1007dcd68.
pub fn delete_root<E: SqlExecutor>(sql: &mut E, id: RootId) -> Result<(), E::Error> {
    sql.execute(DELETE_ROOT, &[SqlValue::Blob(&id.0)])?;
    Ok(())
}

/// The three dirty-node cases dispatched by StorageTransaction::commit at
/// 0x1062f9a24. The type registry must serialize the payload before passing it
/// here; this enum does not recreate its type-specific callbacks.
#[derive(Clone, Copy, Debug)]
pub enum NodeChange<'a> {
    New(SerializedNode<'a>),
    RefcountOnly {
        id: NodeId,
        previous: u32,
        current: u32,
    },
    DataChanged {
        id: NodeId,
        previous: u32,
        current: u32,
        data: &'a [u8],
    },
}

/// 0x1062f9a24: dispatch one dirty handle. A new node whose current count is
/// zero is never inserted. An existing zero-count node is deleted unless the
/// commit's in-memory zero-retention set contains it; retained nodes take the
/// normal update path and enter the reclamation queue.
pub fn commit_node_change<E: SqlExecutor>(
    sql: &mut E,
    change: NodeChange<'_>,
    retain_zero_count: bool,
) -> Result<(), E::Error> {
    match change {
        NodeChange::New(node) => {
            if node.refcount != 0 {
                insert_node(sql, node)?;
            }
        }
        NodeChange::RefcountOnly {
            id,
            previous,
            current,
        } => {
            if current == 0 && !retain_zero_count {
                delete_node(sql, id)?;
            } else if current != previous {
                update_node_refcount(sql, id, previous, current)?;
            }
        }
        NodeChange::DataChanged {
            id,
            previous,
            current,
            data,
        } => {
            if current == 0 && !retain_zero_count {
                delete_node(sql, id)?;
            } else {
                replace_node_data(sql, id, previous, current, data)?;
            }
        }
    }
    Ok(())
}

/// 0x1062f9270: None means unfetched, not necessarily absent.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CachedRefcount(pub Option<u32>);

#[derive(Debug, Eq, PartialEq)]
pub enum EnsureRefcountError<E> {
    Backend(E),
    MissingNode(NodeId),
}

pub trait RefcountReader {
    type Error;
    fn node_refcount(&mut self, id: NodeId) -> Result<Option<u32>, Self::Error>;
}

impl CachedRefcount {
    pub fn ensure<R: RefcountReader>(
        &mut self,
        reader: &mut R,
        id: NodeId,
    ) -> Result<u32, EnsureRefcountError<R::Error>> {
        if let Some(count) = self.0 {
            return Ok(count);
        }
        let count = reader
            .node_refcount(id)
            .map_err(EnsureRefcountError::Backend)?
            .ok_or(EnsureRefcountError::MissingNode(id))?;
        self.0 = Some(count);
        Ok(count)
    }

    /// 0x1002daf38: cloning a storage edge in a write transaction changes
    /// db_rc after `ensure_rc`; the surrounding context marks the handle dirty.
    pub fn clone_in_write<R: RefcountReader>(
        &mut self,
        reader: &mut R,
        id: NodeId,
    ) -> Result<u32, EnsureRefcountError<R::Error>> {
        let current = clone_storage_reference(self.ensure(reader, id)?);
        self.0 = Some(current);
        Ok(current)
    }

    /// 0x1002db28c: dropping a storage edge in a write transaction changes
    /// db_rc. The caller performs the returned unload/retention action.
    pub fn drop_in_write<R: RefcountReader>(
        &mut self,
        reader: &mut R,
        id: NodeId,
        newly_allocated: bool,
        defer_reclamation: bool,
    ) -> Result<DropReferenceResult, EnsureRefcountError<R::Error>> {
        let change =
            drop_storage_reference(self.ensure(reader, id)?, newly_allocated, defer_reclamation);
        self.0 = Some(change.current);
        Ok(change)
    }
}

/// The storage reference count is distinct from the Arc strong count of a
/// `StorageNode` handle. These are the write-transaction updates observed in
/// 0x1002daf38 (clone) and 0x1002db28c (drop). The caller must first use
/// `CachedRefcount::ensure`; read-transaction clones/drops leave this database
/// count alone. Native release arithmetic is unchecked, so these preserve it.
pub fn clone_storage_reference(previous: u32) -> u32 {
    previous.wrapping_add(1)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LastReferenceAction {
    None,
    /// Load the payload if needed, remove its handle, and invoke its registered
    /// destructor (0x1062f7268). Concrete BTree destructors 0x1063428b8,
    /// 0x10633ee18, and 0x10634081c drop child StorageNode references.
    UnloadNow,
    /// Retain the zero-count row for the deferred reclamation pass.
    RetainForReclamation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DropReferenceResult {
    pub current: u32,
    pub action: LastReferenceAction,
}

/// 0x1002db28c: a write-transaction `StorageNode::drop` decrements db_rc.
/// Deferred reclamation applies to preexisting nodes; a newly allocated dirty
/// node is unloaded immediately even while the defer flag is set. This pure
/// decision stops before `ensure_loaded`, registered type destructor, and
/// StorageState cache mutation, which require the surrounding transaction.
pub fn drop_storage_reference(
    previous: u32,
    newly_allocated: bool,
    defer_reclamation: bool,
) -> DropReferenceResult {
    let current = previous.wrapping_sub(1);
    let action = if current != 0 {
        LastReferenceAction::None
    } else if defer_reclamation && !newly_allocated {
        LastReferenceAction::RetainForReclamation
    } else {
        LastReferenceAction::UnloadNow
    };
    DropReferenceResult { current, action }
}

/// 0x1062cddc4 alloc_boxed: durable IDs ascend; read-only transient IDs descend.
/// The binary's initial counter values and collision policy are not recovered here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NodeIdCursors {
    pub next_durable: i64,
    pub next_transient: i64,
}

impl NodeIdCursors {
    pub fn allocate_durable(&mut self) -> NodeId {
        let id = self.next_durable;
        self.next_durable = self.next_durable.wrapping_add(1);
        NodeId(id)
    }

    /// Native code panics at zero; Option preserves the boundary without panicking.
    pub fn allocate_transient(&mut self) -> Option<NodeId> {
        if self.next_transient == 0 {
            return None;
        }
        let id = self.next_transient;
        self.next_transient -= 1;
        Some(NodeId(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct RecordingSql {
        calls: Vec<(&'static str, Vec<OwnedValue>)>,
        fail_on: Option<&'static str>,
    }

    #[derive(Debug, Eq, PartialEq)]
    enum OwnedValue {
        Integer(i64),
        Text(String),
        Blob(Vec<u8>),
    }

    impl SqlExecutor for RecordingSql {
        type Error = ();
        fn execute(&mut self, sql: &'static str, values: &[SqlValue<'_>]) -> Result<u64, ()> {
            let values = values
                .iter()
                .map(|value| match value {
                    SqlValue::Integer(v) => OwnedValue::Integer(*v),
                    SqlValue::Text(v) => OwnedValue::Text((*v).into()),
                    SqlValue::Blob(v) => OwnedValue::Blob(v.to_vec()),
                })
                .collect();
            self.calls.push((sql, values));
            if self.fail_on == Some(sql) {
                return Err(());
            }
            Ok(1)
        }
    }

    #[test]
    fn overflow_boundary_and_row_order_match_native_contract() {
        // Owner boundary: 0x10078a73c then 0x1007f7ba4. A split off-by-one or
        // writing the node row before its overflow row breaks this assertion.
        let mut sql = RecordingSql::default();
        let data = vec![0x41; NODE_CHUNK_BYTES + 1];
        insert_node(
            &mut sql,
            SerializedNode {
                id: NodeId(27),
                refcount: 0,
                type_key: "opaque",
                data: &data,
            },
        )
        .unwrap();
        assert_eq!(sql.calls.len(), 3);
        assert_eq!(sql.calls[0].0, INSERT_OVERFLOW);
        assert_eq!(
            sql.calls[0].1,
            vec![
                OwnedValue::Integer(27),
                OwnedValue::Integer(0),
                OwnedValue::Blob(vec![0x41]),
            ]
        );
        assert_eq!(sql.calls[1].0, INSERT_NODE);
        assert_eq!(
            sql.calls[1].1[3],
            OwnedValue::Blob(vec![0x41; NODE_CHUNK_BYTES])
        );
        assert_eq!(sql.calls[1].1[4], OwnedValue::Integer(2));
        assert_eq!(sql.calls[2].0, INSERT_RECLAMATION);
    }

    #[test]
    fn node_reader_reassembles_ordered_chunks_and_rejects_missing_rows() {
        // 0x1007deb88 reads overflow in index order and compares the number
        // of pieces, including the primary blob, against chunk_count.
        assert_eq!(
            reassemble_node_data(b"head", 3, [b"-middle".as_slice(), b"-tail".as_slice()]),
            Ok(b"head-middle-tail".to_vec()),
        );
        assert_eq!(
            reassemble_node_data(b"head", 3, [b"-middle".as_slice()]),
            Err(ChunkCountMismatch {
                expected: 3,
                actual: 2,
            }),
        );
    }

    #[test]
    fn storage_node_last_reference_chooses_eager_or_deferred_reclamation() {
        // 0x1002daf38 / 0x1002db28c: the database count follows ownership
        // only in a write transaction. A deferred zero edge on an existing
        // node differs from a newly allocated node's zero edge.
        assert_eq!(clone_storage_reference(1), 2);
        assert_eq!(
            drop_storage_reference(2, false, true),
            DropReferenceResult {
                current: 1,
                action: LastReferenceAction::None,
            }
        );
        assert_eq!(
            drop_storage_reference(1, false, true).action,
            LastReferenceAction::RetainForReclamation,
        );
        assert_eq!(
            drop_storage_reference(1, true, true).action,
            LastReferenceAction::UnloadNow,
        );
        assert_eq!(
            drop_storage_reference(1, false, false).action,
            LastReferenceAction::UnloadNow,
        );
    }

    #[test]
    fn refcount_transition_uses_new_value_and_only_changes_queue_at_zero_edge() {
        // Owner boundary: 0x1007f48b0 / assembly 0x1007f48e0-0x1007f4a98.
        // C decompiler argument order is misleading; this catches its inversion.
        let mut sql = RecordingSql::default();
        update_node_refcount(&mut sql, NodeId(7), 4, 0).unwrap();
        update_node_refcount(&mut sql, NodeId(7), 0, 2).unwrap();
        update_node_refcount(&mut sql, NodeId(7), 2, 3).unwrap();
        assert_eq!(
            sql.calls.iter().map(|call| call.0).collect::<Vec<_>>(),
            vec![
                UPDATE_NODE_REFCOUNT,
                INSERT_RECLAMATION,
                UPDATE_NODE_REFCOUNT,
                DELETE_RECLAMATION,
                UPDATE_NODE_REFCOUNT,
            ]
        );
        assert_eq!(sql.calls[0].1[0], OwnedValue::Integer(0));
        assert_eq!(sql.calls[2].1[0], OwnedValue::Integer(2));
        assert_eq!(sql.calls[4].1[0], OwnedValue::Integer(3));
    }

    #[test]
    fn transaction_rolls_back_callback_and_commit_failures() {
        // 0x105e67694 and 0x105e701fc. The executor only records statements;
        // it does not supply the rollback behavior being asserted.
        let mut callback_failure = RecordingSql::default();
        let result: Result<(), ()> =
            transact(&mut callback_failure, BeginMode::Immediate, |_| Err(()));
        assert_eq!(result, Err(()));
        assert_eq!(
            callback_failure
                .calls
                .iter()
                .map(|call| call.0)
                .collect::<Vec<_>>(),
            vec![BEGIN_IMMEDIATE, ROLLBACK],
        );

        let mut commit_failure = RecordingSql {
            fail_on: Some(COMMIT),
            ..RecordingSql::default()
        };
        let result: Result<(), ()> = transact(&mut commit_failure, BeginMode::Deferred, |_| Ok(()));
        assert_eq!(result, Err(()));
        assert_eq!(
            commit_failure
                .calls
                .iter()
                .map(|call| call.0)
                .collect::<Vec<_>>(),
            vec![BEGIN, COMMIT, ROLLBACK],
        );
    }

    #[test]
    fn dirty_node_zero_count_dispatch_matches_commit_branches() {
        // 0x1062f9a24: COW allocations with no references are not persisted;
        // existing zero-count nodes are deleted or queued based on retention.
        let mut sql = RecordingSql::default();
        commit_node_change(
            &mut sql,
            NodeChange::New(SerializedNode {
                id: NodeId(1),
                refcount: 0,
                type_key: "opaque",
                data: b"x",
            }),
            false,
        )
        .unwrap();
        assert!(sql.calls.is_empty());
        commit_node_change(
            &mut sql,
            NodeChange::RefcountOnly {
                id: NodeId(2),
                previous: 1,
                current: 0,
            },
            false,
        )
        .unwrap();
        assert_eq!(
            sql.calls.iter().map(|call| call.0).collect::<Vec<_>>(),
            vec![DELETE_NODE, DELETE_OVERFLOW, DELETE_RECLAMATION],
        );
        sql.calls.clear();
        commit_node_change(
            &mut sql,
            NodeChange::RefcountOnly {
                id: NodeId(2),
                previous: 1,
                current: 0,
            },
            true,
        )
        .unwrap();
        assert_eq!(
            sql.calls.iter().map(|call| call.0).collect::<Vec<_>>(),
            vec![UPDATE_NODE_REFCOUNT, INSERT_RECLAMATION],
        );
    }
}

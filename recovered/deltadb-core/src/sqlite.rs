//! Working rusqlite binding for the hand-reconstructed storage SQL.
//!
//! Delta.app embeds rusqlite 0.40.2, but this adapter is new reconstruction
//! code, not a decompilation of its connection wrapper. The SQL and storage
//! state transitions are defined in `storage`; a caller supplies a connection.

use rusqlite::{params_from_iter, types::Value, Connection};
use std::collections::VecDeque;

use crate::storage::{
    delete_node, get_unreferenced_node_ids, reassemble_node_data, ChunkCountMismatch, NodeId,
    SqlExecutor, SqlIntegerQuery, SqlValue, SELECT_NODE_DATA, SELECT_OVERFLOW,
};

/// Borrow an existing SQLite connection for recovered node/root operations.
/// The caller configures its connection and chooses the transaction boundary.
pub struct RusqliteAdapter<'connection> {
    connection: &'connection mut Connection,
}

impl<'connection> RusqliteAdapter<'connection> {
    pub fn new(connection: &'connection mut Connection) -> Self {
        Self { connection }
    }
}

fn bind_values(values: &[SqlValue<'_>]) -> Vec<Value> {
    values
        .iter()
        .map(|value| match value {
            SqlValue::Integer(value) => Value::Integer(*value),
            SqlValue::Text(value) => Value::Text((*value).to_owned()),
            SqlValue::Blob(value) => Value::Blob((*value).to_vec()),
        })
        .collect()
}

impl SqlExecutor for RusqliteAdapter<'_> {
    type Error = rusqlite::Error;

    fn execute(&mut self, sql: &'static str, values: &[SqlValue<'_>]) -> Result<u64, Self::Error> {
        let values = bind_values(values);
        self.connection
            .execute(sql, params_from_iter(values.iter()))
            .map(|changed| changed as u64)
    }
}

impl SqlIntegerQuery for RusqliteAdapter<'_> {
    type Error = rusqlite::Error;

    fn query_integer_column(
        &mut self,
        sql: &'static str,
        values: &[SqlValue<'_>],
    ) -> Result<Vec<i64>, Self::Error> {
        let values = bind_values(values);
        let mut statement = self.connection.prepare(sql)?;
        let rows =
            statement.query_map(params_from_iter(values.iter()), |row| row.get::<_, i64>(0))?;
        rows.collect()
    }
}

/// A loaded queued node before registry-specific deserialization. Its persisted
/// type key must be resolved by the caller's actual registry implementation.
#[derive(Debug, Eq, PartialEq)]
pub struct ReclamationNode {
    pub id: NodeId,
    pub type_key: String,
    pub data: Vec<u8>,
    pub refcount: i64,
}

#[derive(Debug)]
pub enum ReclamationError<E> {
    Sqlite(rusqlite::Error),
    MissingNode(NodeId),
    NonzeroQueuedRefcount {
        id: NodeId,
        refcount: i64,
    },
    ChunkCountMismatch {
        id: NodeId,
        mismatch: ChunkCountMismatch,
    },
    TypedUnload(E),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReclamationSlice {
    NoWork,
    Reclaimed { count: usize, more_work: bool },
}

impl RusqliteAdapter<'_> {
    fn load_reclamation_node<E>(
        &mut self,
        id: NodeId,
    ) -> Result<ReclamationNode, ReclamationError<E>> {
        use rusqlite::{params, OptionalExtension};

        // load_node_data 0x1007deb88; janitor caller 0x10018de7c.
        let (type_key, head, refcount, chunk_count): (String, Vec<u8>, i64, i64) = self
            .connection
            .query_row(SELECT_NODE_DATA, params![id.0], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .optional()
            .map_err(ReclamationError::Sqlite)?
            .ok_or(ReclamationError::MissingNode(id))?;
        let data = if chunk_count > 1 {
            let mut statement = self
                .connection
                .prepare(SELECT_OVERFLOW)
                .map_err(ReclamationError::Sqlite)?;
            let overflow: Vec<Vec<u8>> = statement
                .query_map(params![id.0], |row| row.get(0))
                .map_err(ReclamationError::Sqlite)?
                .collect::<rusqlite::Result<_>>()
                .map_err(ReclamationError::Sqlite)?;
            reassemble_node_data(&head, chunk_count, overflow.iter().map(Vec::as_slice))
                .map_err(|mismatch| ReclamationError::ChunkCountMismatch { id, mismatch })?
        } else {
            head
        };
        Ok(ReclamationNode {
            id,
            type_key,
            data,
            refcount,
        })
    }
}

/// Reconstructs the count-bounded *node phase* of `StorageTransaction::reclaim_space`
/// at 0x10018de7c (the timed variant is 0x101cfee1c). It runs inside the caller's
/// existing write transaction; use `storage::transact` around it. The callback
/// must resolve the persisted type key, deserialize and unload the typed node,
/// and release its child references. It can append newly deferred child IDs to
/// `pending` for the same slice. Its registry and in-memory handle behavior are
/// intentionally outside this reconstruction.
///
/// The callback-owned pending list is staged locally, so a returned error does
/// not remove IDs from the caller's list. SQL changes still require the caller's
/// transaction rollback. This function does not implement history reclamation,
/// the GPUI deadline, or the native in-memory handle cache.
pub fn reclaim_node_slice<E>(
    db: &mut RusqliteAdapter<'_>,
    deferred: &mut VecDeque<NodeId>,
    budget: usize,
    mut unload_typed: impl FnMut(
        &mut RusqliteAdapter<'_>,
        &ReclamationNode,
        &mut VecDeque<NodeId>,
    ) -> Result<(), E>,
) -> Result<ReclamationSlice, ReclamationError<E>> {
    if budget == 0 {
        return Ok(ReclamationSlice::NoWork);
    }
    // 0x10018de7c: vtable +0x150, then queue candidates before in-context IDs.
    let queued = get_unreferenced_node_ids(db, budget).map_err(ReclamationError::Sqlite)?;
    let mut pending = deferred.clone();
    let mut count = 0;
    let mut queued = queued.into_iter();
    while count < budget {
        let (id, from_sql_queue) = if let Some(id) = queued.next() {
            (id, true)
        } else if let Some(id) = pending.pop_front() {
            (id, false)
        } else {
            break;
        };
        let node = db.load_reclamation_node(id)?;
        // The native queued-row branch rejects a loaded nonzero refcount;
        // the in-context branch relies on its pending-zero state instead.
        if from_sql_queue && node.refcount != 0 {
            return Err(ReclamationError::NonzeroQueuedRefcount {
                id,
                refcount: node.refcount,
            });
        }
        // 0x10018de7c: registry lookup -> load_from_bytes -> remove_node ->
        // unload. The callback owns these type-specific effects.
        unload_typed(db, &node, &mut pending).map_err(ReclamationError::TypedUnload)?;
        if from_sql_queue {
            // vtable +0x168 only for a candidate originating in the SQL queue.
            delete_node(db, id).map_err(ReclamationError::Sqlite)?;
        }
        count += 1;
    }
    if count == 0 {
        return Ok(ReclamationSlice::NoWork);
    }
    // 0x10018de7c: after a nonempty slice, probe one queued row and the
    // pending set to report whether a subsequent slice may have work.
    let more_work = !pending.is_empty()
        || !get_unreferenced_node_ids(db, 1)
            .map_err(ReclamationError::Sqlite)?
            .is_empty();
    *deferred = pending;
    Ok(ReclamationSlice::Reclaimed { count, more_work })
}

#[cfg(test)]
mod tests {
    use rusqlite::{params, OptionalExtension};

    use super::*;
    use crate::schema::{decode_blob_node, encode_blob_node};
    use crate::storage::{
        get_unreferenced_node_count, get_unreferenced_node_ids, insert_node, reassemble_node_data,
        transact, update_node_refcount, BeginMode, NodeId, SerializedNode, NODE_CHUNK_BYTES,
        SELECT_NODE_DATA, SELECT_OVERFLOW,
    };

    // Each statement is byte-exact recovered binary SQL, including its
    // original spelling and comparison operators.
    const CORE_SCHEMA: [&str; 5] = [
        include_str!("../../../analysis/resources/sql/c8b819ebf9bbcf3d5f336174a53bfca8a729e1db6f1f8e6103bc1c3e819b8f43.sql"),
        include_str!("../../../analysis/resources/sql/651590e680ab89c54835bc8df6c70e44f90fd1a219576c402cabc048ebf0c359.sql"),
        include_str!("../../../analysis/resources/sql/e5b15c223b29c350ed9066436fd99ebc7be7a2aa1f387ca1efff10c84505108d.sql"),
        include_str!("../../../analysis/resources/sql/7b09d96976f911b34274dd95b47baa0a64fb40e8491b92bdaf4448bebae5aff4.sql"),
        include_str!("../../../analysis/resources/sql/090ee8542ab4d78599e26943b094bc155f95dd556d643c820e3ec7eda7d3d8c5.sql"),
    ];

    #[test]
    fn recovered_sqlite_boundary_commits_chunks_transitions_queue_and_rolls_back_failure(
    ) -> rusqlite::Result<()> {
        // Owner-boundary contract: a broken parameter binding, overflow order,
        // transaction command, or queue edge causes an observable DB failure.
        let mut connection = Connection::open_in_memory()?;
        for sql in CORE_SCHEMA {
            connection.execute(sql, [])?;
        }

        let mut payload = vec![b'a'; NODE_CHUNK_BYTES];
        payload.extend_from_slice(b"-tail");
        let id = NodeId(41);
        {
            let mut db = RusqliteAdapter::new(&mut connection);
            transact(&mut db, BeginMode::Immediate, |db| {
                insert_node(
                    db,
                    SerializedNode {
                        id,
                        refcount: 1,
                        type_key: "Rope.BTreeNode",
                        data: &payload,
                    },
                )
            })?;
            assert_eq!(get_unreferenced_node_count(&mut db)?, 0);
            transact(&mut db, BeginMode::Immediate, |db| {
                update_node_refcount(db, id, 1, 0)
            })?;
            assert_eq!(get_unreferenced_node_ids(&mut db, 5)?, vec![id]);
            assert_eq!(get_unreferenced_node_count(&mut db)?, 1);
            transact(&mut db, BeginMode::Immediate, |db| {
                update_node_refcount(db, id, 0, 1)
            })?;
            assert!(get_unreferenced_node_ids(&mut db, 5)?.is_empty());

            let failed = transact(&mut db, BeginMode::Immediate, |db| {
                for _ in 0..2 {
                    insert_node(
                        db,
                        SerializedNode {
                            id: NodeId(42),
                            refcount: 1,
                            type_key: "Rope.BTreeNode",
                            data: b"rolled back",
                        },
                    )?;
                }
                Ok(())
            });
            assert!(failed.is_err());
        }

        let (type_key, head, refcount, chunk_count): (String, Vec<u8>, i64, i64) = connection
            .query_row(SELECT_NODE_DATA, params![id.0], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?;
        assert_eq!(type_key, "Rope.BTreeNode");
        assert_eq!(refcount, 1);
        let overflow: Vec<Vec<u8>> = connection
            .prepare(SELECT_OVERFLOW)?
            .query_map(params![id.0], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        assert_eq!(
            reassemble_node_data(&head, chunk_count, overflow.iter().map(Vec::as_slice)).unwrap(),
            payload
        );
        assert!(connection
            .query_row(SELECT_NODE_DATA, params![42], |row| row.get::<_, i64>(2))
            .optional()?
            .is_none());
        Ok(())
    }

    #[test]
    fn janitor_slice_respects_budget_and_distinguishes_queued_from_deferred_nodes(
    ) -> rusqlite::Result<()> {
        let mut connection = Connection::open_in_memory()?;
        for sql in CORE_SCHEMA {
            connection.execute(sql, [])?;
        }
        // `Blob` is a registered persisted type with a recovered codec. Use
        // high-entropy fixture bytes so its compressed envelope still crosses
        // the native 1,000,000-byte SQL chunk boundary.
        let mut source = vec![0_u8; NODE_CHUNK_BYTES + 8_192];
        let mut random_state = 0x1234_5678_9abc_def0_u64;
        for byte in &mut source {
            random_state ^= random_state << 13;
            random_state ^= random_state >> 7;
            random_state ^= random_state << 17;
            *byte = (random_state >> 24) as u8;
        }
        let payload = encode_blob_node(&source);
        assert!(payload.len() > NODE_CHUNK_BYTES);
        let second = encode_blob_node(b"second");
        let deferred_data = encode_blob_node(b"deferred");
        let mut deferred = VecDeque::from([NodeId(52)]);
        let mut seen = Vec::new();
        {
            let mut db = RusqliteAdapter::new(&mut connection);
            transact(&mut db, BeginMode::Immediate, |db| {
                for (id, refcount, data) in [
                    (NodeId(50), 0, payload.as_slice()),
                    (NodeId(51), 0, second.as_slice()),
                    (NodeId(52), 1, deferred_data.as_slice()),
                ] {
                    insert_node(
                        db,
                        SerializedNode {
                            id,
                            refcount,
                            type_key: "Blob",
                            data,
                        },
                    )?;
                }
                Ok(())
            })?;

            let failed = transact(&mut db, BeginMode::Immediate, |db| {
                reclaim_node_slice(db, &mut deferred, 2, |_, node, _| {
                    if node.id == NodeId(51) {
                        Err(rusqlite::Error::InvalidQuery)
                    } else {
                        Ok(())
                    }
                })
                .map_err(|error| match error {
                    ReclamationError::Sqlite(error) | ReclamationError::TypedUnload(error) => error,
                    other => panic!("unexpected reclamation error: {other:?}"),
                })?;
                Ok(())
            });
            assert!(failed.is_err());
            assert_eq!(
                get_unreferenced_node_ids(&mut db, 3)?,
                vec![NodeId(50), NodeId(51)]
            );
            assert_eq!(deferred, VecDeque::from([NodeId(52)]));

            transact(&mut db, BeginMode::Immediate, |db| {
                for (expected, more_work) in
                    [(NodeId(50), true), (NodeId(51), true), (NodeId(52), false)]
                {
                    let result = reclaim_node_slice(db, &mut deferred, 1, |_, node, _| {
                        assert_eq!(node.id, expected);
                        assert_eq!(node.type_key, "Blob");
                        let decoded = decode_blob_node(&node.data).unwrap();
                        match node.id {
                            NodeId(50) => assert_eq!(decoded, source),
                            NodeId(51) => assert_eq!(decoded, b"second"),
                            NodeId(52) => assert_eq!(decoded, b"deferred"),
                            _ => unreachable!(),
                        }
                        seen.push(node.id);
                        Ok::<(), ()>(())
                    })
                    .unwrap();
                    assert_eq!(
                        result,
                        ReclamationSlice::Reclaimed {
                            count: 1,
                            more_work
                        }
                    );
                }
                assert_eq!(get_unreferenced_node_count(db)?, 0);
                assert_eq!(
                    reclaim_node_slice(db, &mut deferred, 1, |_, _, _| Ok::<(), ()>(())).unwrap(),
                    ReclamationSlice::NoWork
                );
                Ok(())
            })?;
        }
        assert_eq!(seen, [NodeId(50), NodeId(51), NodeId(52)]);
        assert!(deferred.is_empty());
        for id in [50, 51] {
            assert!(connection
                .query_row(SELECT_NODE_DATA, params![id], |row| row.get::<_, i64>(2))
                .optional()?
                .is_none());
        }
        assert_eq!(
            connection.query_row(SELECT_NODE_DATA, params![52], |row| row.get::<_, i64>(2))?,
            1
        );
        assert_eq!(
            connection.query_row("SELECT COUNT(*) FROM node_overflow_chunks", [], |row| row
                .get::<_, i64>(
                0
            ))?,
            0
        );
        Ok(())
    }
}

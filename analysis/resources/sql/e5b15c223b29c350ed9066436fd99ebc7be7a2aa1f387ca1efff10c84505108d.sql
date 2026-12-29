CREATE TABLE IF NOT EXISTS node_overflow_chunks (
                node_id INTEGER NOT NULL,
                chunk_index INTEGER NOT NULL,
                data BLOB NOT NULL,
                PRIMARY KEY (node_id, chunk_index)
            ) WITHOUT ROWID
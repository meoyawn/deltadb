CREATE TABLE IF NOT EXISTS history_delta_value_overflow_chunks (
                history_key INTEGER NOT NULL,
                actor INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                chunk_index INTEGER NOT NULL,
                data BLOB NOT NULL,
                PRIMARY KEY (history_key, actor, timestamp, chunk_index)
            ) WITHOUT ROWID
CREATE TABLE IF NOT EXISTS history_delta_values (
                history_key INTEGER NOT NULL,
                actor INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                value BLOB NOT NULL,
                chunk_count INTEGER NOT NULL DEFAULT 1,
                schema_version INTEGER NOT NULL,
                pack_id INTEGER,
                pack_offset INTEGER,
                value_len INTEGER,
                PRIMARY KEY (history_key, actor, timestamp)
            ) WITHOUT ROWID
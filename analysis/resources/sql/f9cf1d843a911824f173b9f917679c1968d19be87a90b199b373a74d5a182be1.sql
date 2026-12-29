CREATE TABLE IF NOT EXISTS history_delta_value_packs (
                history_key INTEGER NOT NULL,
                pack_id INTEGER NOT NULL,
                uncompressed_len INTEGER NOT NULL,
                live_len INTEGER NOT NULL,
                data BLOB NOT NULL,
                PRIMARY KEY (history_key, pack_id)
            ) WITHOUT ROWID
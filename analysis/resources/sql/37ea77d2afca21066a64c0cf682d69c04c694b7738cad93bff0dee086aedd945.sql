CREATE TABLE IF NOT EXISTS history_replication_sealed_packs (
                history_key INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                generation INTEGER NOT NULL,
                delta_batch_count INTEGER NOT NULL,
                timeline_update_count INTEGER NOT NULL,
                encoded_timeline_updates BLOB NOT NULL,
                first_entry_index INTEGER,
                last_entry_index INTEGER,
                delta_byte_len INTEGER,
                PRIMARY KEY (history_key, sequence),
                CHECK (generation >= 0),
                CHECK (delta_batch_count >= 0),
                CHECK (timeline_update_count >= 0)
            ) WITHOUT ROWID
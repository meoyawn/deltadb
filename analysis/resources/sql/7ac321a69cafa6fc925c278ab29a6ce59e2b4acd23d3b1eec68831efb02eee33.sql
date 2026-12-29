CREATE TABLE IF NOT EXISTS history_replication_outbox_entries (
                history_key INTEGER NOT NULL,
                entry_index INTEGER NOT NULL,
                pack_sequence INTEGER NOT NULL,
                delta_actor INTEGER NOT NULL,
                delta_timestamp INTEGER NOT NULL,
                encoded_entry_byte_len INTEGER NOT NULL,
                PRIMARY KEY (history_key, entry_index),
                UNIQUE (history_key, delta_actor, delta_timestamp),
                CHECK (pack_sequence >= 0),
                CHECK (encoded_entry_byte_len >= 0)
            ) WITHOUT ROWID
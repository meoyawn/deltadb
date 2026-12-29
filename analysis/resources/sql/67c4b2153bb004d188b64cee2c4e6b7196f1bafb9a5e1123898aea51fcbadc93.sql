CREATE TABLE IF NOT EXISTS history_replication_outbox_states (
                history_key INTEGER PRIMARY KEY,
                next_entry_index INTEGER NOT NULL DEFAULT 0,
                active_pack_sequence INTEGER NOT NULL DEFAULT 0,
                total_entry_count INTEGER NOT NULL DEFAULT 0,
                total_delta_batch_count INTEGER NOT NULL DEFAULT 0,
                total_delta_byte_len INTEGER NOT NULL DEFAULT 0,
                open_delta_batch_count INTEGER NOT NULL DEFAULT 0,
                open_timeline_update_count INTEGER NOT NULL DEFAULT 0,
                open_delta_byte_len INTEGER NOT NULL DEFAULT 0,
                sealed_pack_count INTEGER NOT NULL DEFAULT 0,
                CHECK (total_entry_count >= 0),
                CHECK (total_delta_batch_count >= 0),
                CHECK (total_delta_byte_len >= 0),
                CHECK (open_delta_batch_count >= 0),
                CHECK (open_timeline_update_count >= 0),
                CHECK (open_delta_byte_len >= 0),
                CHECK (sealed_pack_count >= 0)
            ) WITHOUT ROWID
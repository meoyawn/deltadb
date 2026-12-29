CREATE TABLE IF NOT EXISTS history_replication_archive_packs (
                history_key INTEGER NOT NULL,
                generation INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                encoded_byte_len INTEGER NOT NULL,
                delta_batch_count INTEGER NOT NULL,
                format_version INTEGER NOT NULL,
                delta_ranges TEXT,
                next_delta_index_to_prune INTEGER,
                PRIMARY KEY (history_key, generation, sequence),
                CHECK (generation >= 0),
                CHECK (sequence >= 0),
                CHECK (encoded_byte_len > 0),
                CHECK (delta_batch_count >= 0),
                CHECK (format_version > 0),
                CHECK (
                    next_delta_index_to_prune IS NULL
                    OR next_delta_index_to_prune >= 0
                )
            ) WITHOUT ROWID
CREATE TABLE history_replication_sealed_packs_v57 (
                history_key INTEGER NOT NULL,
                sequence INTEGER NOT NULL,
                generation INTEGER NOT NULL,
                delta_batch_count INTEGER NOT NULL,
                timeline_update_count INTEGER NOT NULL,
                encoded_timeline_updates BLOB NOT NULL,
                PRIMARY KEY (history_key, sequence),
                CHECK (generation >= 0),
                CHECK (delta_batch_count >= 0),
                CHECK (timeline_update_count >= 0)
            ) WITHOUT ROWID
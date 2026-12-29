CREATE TABLE IF NOT EXISTS history_replica_states (
                history_key INTEGER PRIMARY KEY,
                generation INTEGER NOT NULL,
                last_applied_sequence INTEGER,
                highest_announced_sequence INTEGER NOT NULL,
                CHECK (generation >= 0),
                CHECK (last_applied_sequence IS NULL OR last_applied_sequence >= 0),
                CHECK (highest_announced_sequence >= 0),
                CHECK (
                    last_applied_sequence IS NULL
                    OR last_applied_sequence <= highest_announced_sequence
                )
            ) WITHOUT ROWID
CREATE TABLE IF NOT EXISTS history_checkpoint_satisfied_delta_ids (
                    history_key INTEGER NOT NULL,
                    timeline_actor INTEGER NOT NULL,
                    timeline_timestamp INTEGER NOT NULL,
                    actor INTEGER NOT NULL,
                    timestamp INTEGER NOT NULL,
                    PRIMARY KEY (
                        history_key, timeline_actor, timeline_timestamp, actor, timestamp
                    )
                ) WITHOUT ROWID
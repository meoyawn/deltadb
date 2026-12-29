CREATE TABLE IF NOT EXISTS history_checkpoint_builder_timeline_states (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                observed_through_sequence INTEGER NOT NULL,
                desired_settled_through_sequence INTEGER,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp),
                CHECK (observed_through_sequence >= 0),
                CHECK (
                    desired_settled_through_sequence IS NULL
                    OR desired_settled_through_sequence >= 0
                )
            ) WITHOUT ROWID
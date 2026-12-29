CREATE TABLE IF NOT EXISTS history_checkpoint_satisfied_versions (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                position INTEGER NOT NULL,
                version TEXT NOT NULL,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp, position)
            ) WITHOUT ROWID
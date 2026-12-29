CREATE TABLE IF NOT EXISTS history_timeline_runtime_states (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                concurrency_cutoff_version TEXT NOT NULL DEFAULT '',
                head_version TEXT NOT NULL DEFAULT '',
                last_epoch_began_at_ms INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp)
            ) WITHOUT ROWID
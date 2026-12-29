CREATE TABLE IF NOT EXISTS history_recently_incorporated_deltas (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                position INTEGER NOT NULL,
                actor INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                parent_version TEXT NOT NULL,
                incorporated_at_ms INTEGER NOT NULL,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp, position)
            ) WITHOUT ROWID
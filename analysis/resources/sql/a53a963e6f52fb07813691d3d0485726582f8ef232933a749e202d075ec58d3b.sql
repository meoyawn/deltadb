CREATE TABLE IF NOT EXISTS history_connection_states (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                actor INTEGER NOT NULL,
                source_version TEXT NOT NULL,
                value BLOB NOT NULL,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp, actor)
            ) WITHOUT ROWID
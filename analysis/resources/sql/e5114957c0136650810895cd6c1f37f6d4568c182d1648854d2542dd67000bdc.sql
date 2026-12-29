CREATE TABLE IF NOT EXISTS history_replication_active_timeline_updates (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp)
            ) WITHOUT ROWID
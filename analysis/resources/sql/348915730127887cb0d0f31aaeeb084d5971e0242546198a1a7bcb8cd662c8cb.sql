CREATE TABLE IF NOT EXISTS history_epochs (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                epoch INTEGER NOT NULL,
                version TEXT NOT NULL,
                max_timestamp INTEGER NOT NULL,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp, epoch)
            ) WITHOUT ROWID
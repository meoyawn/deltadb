CREATE TABLE IF NOT EXISTS history_timelines (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                version TEXT,
                version_key INTEGER,
                fork_metadata BLOB,
                remote_origin INTEGER NOT NULL DEFAULT 0,
                pending_creation_version TEXT,
                boundary_version TEXT,
                origin_is_known INTEGER NOT NULL DEFAULT 0,
                origin_actor INTEGER,
                origin_timestamp INTEGER,
                origin_version TEXT,
                epoch_count INTEGER NOT NULL DEFAULT 0,
                ancestors BLOB,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp)
            ) WITHOUT ROWID
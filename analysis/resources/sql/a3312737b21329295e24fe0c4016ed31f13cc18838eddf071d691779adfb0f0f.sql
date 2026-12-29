CREATE TABLE IF NOT EXISTS history_delta_nodes (
                history_key INTEGER NOT NULL,
                actor INTEGER NOT NULL,
                start_timestamp INTEGER NOT NULL,
                end_timestamp INTEGER,
                parent_version TEXT NOT NULL,
                parent_version_key INTEGER NOT NULL,
                application_parent_version TEXT,
                replication_archive_pack_sequence INTEGER,
                PRIMARY KEY (history_key, actor, start_timestamp)
            ) WITHOUT ROWID
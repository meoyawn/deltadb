CREATE TABLE IF NOT EXISTS history_dependencies (
                history_key INTEGER NOT NULL,
                dependency_history_uuid BLOB NOT NULL,
                PRIMARY KEY (history_key, dependency_history_uuid)
            ) WITHOUT ROWID
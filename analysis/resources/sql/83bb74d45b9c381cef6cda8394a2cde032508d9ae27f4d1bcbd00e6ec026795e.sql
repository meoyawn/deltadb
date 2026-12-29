CREATE TABLE IF NOT EXISTS history_versions (
                history_key INTEGER NOT NULL,
                version_key INTEGER NOT NULL,
                version TEXT NOT NULL,
                PRIMARY KEY (history_key, version_key),
                UNIQUE (history_key, version)
            ) WITHOUT ROWID
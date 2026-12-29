CREATE TABLE IF NOT EXISTS history_unpushed_delta_ids (
                history_key INTEGER NOT NULL,
                position INTEGER NOT NULL,
                actor INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                PRIMARY KEY (history_key, position)
            ) WITHOUT ROWID
CREATE TABLE IF NOT EXISTS history_actors (
                history_key INTEGER NOT NULL,
                actor_ordinal INTEGER NOT NULL,
                actor TEXT NOT NULL,
                PRIMARY KEY (history_key, actor_ordinal),
                UNIQUE (history_key, actor)
            ) WITHOUT ROWID
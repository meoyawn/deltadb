CREATE TABLE IF NOT EXISTS app_settled_subagents (
            child TEXT PRIMARY KEY NOT NULL,
            thread_id TEXT NOT NULL,
            version TEXT NOT NULL,
            last_used_ms INTEGER NOT NULL
        ) WITHOUT ROWID
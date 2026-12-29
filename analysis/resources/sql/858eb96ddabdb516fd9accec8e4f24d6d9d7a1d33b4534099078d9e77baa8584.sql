CREATE TABLE IF NOT EXISTS app_worktrees (
            history_id BLOB PRIMARY KEY NOT NULL,
            repository_id BLOB NOT NULL,
            cloud_worktree_id TEXT UNIQUE,
            last_used_at INTEGER,
            state BLOB,
            CHECK ((last_used_at IS NULL) = (state IS NULL))
        )
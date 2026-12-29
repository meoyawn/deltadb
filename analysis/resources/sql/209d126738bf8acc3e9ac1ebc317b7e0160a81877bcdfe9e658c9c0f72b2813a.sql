CREATE TABLE IF NOT EXISTS app_worktree_mounts (
            namespace TEXT NOT NULL,
            worktree_id BLOB NOT NULL,
            repository_id BLOB NOT NULL,
            state BLOB NOT NULL,
            PRIMARY KEY (namespace, worktree_id)
        )
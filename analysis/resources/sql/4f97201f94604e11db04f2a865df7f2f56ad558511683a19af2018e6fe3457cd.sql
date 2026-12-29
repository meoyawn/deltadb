CREATE TABLE IF NOT EXISTS app_history_reclamations (
            workspace_id BLOB NOT NULL,
            thread_id TEXT NOT NULL,
            history_id BLOB NOT NULL,
            PRIMARY KEY (workspace_id, thread_id, history_id)
        )
CREATE TABLE IF NOT EXISTS app_unreferenced_history_reclamations (
            history_id BLOB PRIMARY KEY,
            reclaimed_at INTEGER NOT NULL
        )
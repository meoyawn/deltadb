CREATE TABLE IF NOT EXISTS app_thread_mount_owners (
            thread_id TEXT NOT NULL,
            owner TEXT NOT NULL,
            state_json TEXT NOT NULL,
            history_id BLOB NOT NULL,
            thread_stub BLOB,
            PRIMARY KEY (thread_id, owner)
        )
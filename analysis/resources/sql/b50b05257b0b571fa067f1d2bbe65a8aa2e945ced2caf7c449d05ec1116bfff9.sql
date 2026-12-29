CREATE TABLE IF NOT EXISTS app_repositories (
            id BLOB PRIMARY KEY,
            repository_index INTEGER NOT NULL,
            state BLOB NOT NULL
        )
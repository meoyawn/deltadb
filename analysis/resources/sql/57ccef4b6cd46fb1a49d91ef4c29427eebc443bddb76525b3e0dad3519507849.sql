CREATE TABLE IF NOT EXISTS app_repository_checkout_preferences (
            repository_id BLOB PRIMARY KEY,
            use_existing_checkout INTEGER NOT NULL
        )
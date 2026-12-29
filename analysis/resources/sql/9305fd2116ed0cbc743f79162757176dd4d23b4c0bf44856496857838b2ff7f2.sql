CREATE TABLE IF NOT EXISTS app_model_usage_state (
            singleton INTEGER PRIMARY KEY CHECK (singleton = 0),
            tracking_since_ms INTEGER NOT NULL,
            last_pruned_day INTEGER NOT NULL
        ) WITHOUT ROWID
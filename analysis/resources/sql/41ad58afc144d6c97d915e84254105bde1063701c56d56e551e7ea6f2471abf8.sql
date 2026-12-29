CREATE TABLE IF NOT EXISTS app_model_usage_daily (
            day INTEGER NOT NULL,
            access_provider TEXT NOT NULL,
            model_provider TEXT NOT NULL,
            model TEXT NOT NULL,
            pricing_tier TEXT NOT NULL,
            request_count INTEGER NOT NULL CHECK (request_count >= 0),
            input_tokens INTEGER NOT NULL CHECK (input_tokens >= 0),
            output_tokens INTEGER NOT NULL CHECK (output_tokens >= 0),
            cache_write_tokens INTEGER NOT NULL CHECK (cache_write_tokens >= 0),
            cache_read_tokens INTEGER NOT NULL CHECK (cache_read_tokens >= 0),
            cache_write_request_count INTEGER NOT NULL
                CHECK (cache_write_request_count >= 0),
            PRIMARY KEY (
                day, access_provider, model_provider, model, pricing_tier
            )
        ) WITHOUT ROWID
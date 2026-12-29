CREATE TABLE IF NOT EXISTS history_run_headers (
    history_key INTEGER NOT NULL, actor INTEGER NOT NULL, start INTEGER NOT NULL,
    encoding_version INTEGER NOT NULL,
    batches BLOB NOT NULL CHECK(length(batches) <= 1000000),
    PRIMARY KEY(history_key, actor, start)
) WITHOUT ROWID
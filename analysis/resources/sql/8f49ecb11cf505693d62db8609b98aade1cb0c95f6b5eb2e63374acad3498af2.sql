CREATE TABLE IF NOT EXISTS snapshot_evolutions (
        evolution_uuid BLOB PRIMARY KEY,
        history_key INTEGER NOT NULL,
        base_version BLOB NOT NULL,
        target_version BLOB NOT NULL,
        phase INTEGER NOT NULL,
        next_operation_index INTEGER NOT NULL,
        operation_count INTEGER NOT NULL,
        target_cut INTEGER,
        encoded_delta_bytes INTEGER NOT NULL,
        UNIQUE (history_key, base_version, target_version)
    ) WITHOUT ROWID
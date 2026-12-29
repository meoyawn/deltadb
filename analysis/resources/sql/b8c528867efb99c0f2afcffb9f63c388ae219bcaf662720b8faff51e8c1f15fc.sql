CREATE TABLE IF NOT EXISTS snapshot_evolution_operations (
        evolution_uuid BLOB NOT NULL,
        operation_index INTEGER NOT NULL,
        operation BLOB NOT NULL,
        PRIMARY KEY (evolution_uuid, operation_index)
    ) WITHOUT ROWID
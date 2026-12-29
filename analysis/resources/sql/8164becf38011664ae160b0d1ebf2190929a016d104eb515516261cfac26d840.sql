CREATE TABLE IF NOT EXISTS snapshot_evolution_pins (
        evolution_uuid BLOB NOT NULL,
        version BLOB NOT NULL,
        reference_count INTEGER NOT NULL CHECK (reference_count > 0),
        PRIMARY KEY (evolution_uuid, version)
    ) WITHOUT ROWID
CREATE TABLE IF NOT EXISTS snapshot_evolution_cut_versions (
        evolution_uuid BLOB NOT NULL,
        cut_id INTEGER NOT NULL,
        version BLOB NOT NULL,
        PRIMARY KEY (evolution_uuid, cut_id)
    ) WITHOUT ROWID
CREATE TABLE IF NOT EXISTS snapshot_evolution_work (
        work_order INTEGER PRIMARY KEY AUTOINCREMENT,
        evolution_uuid BLOB NOT NULL UNIQUE
    )
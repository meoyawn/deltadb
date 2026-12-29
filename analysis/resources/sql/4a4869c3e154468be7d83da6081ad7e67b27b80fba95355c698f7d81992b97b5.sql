CREATE TABLE IF NOT EXISTS history_timeline_snapshot_evolution_states (
        history_key INTEGER NOT NULL,
        timeline_actor INTEGER NOT NULL,
        timeline_timestamp INTEGER NOT NULL,
        target_version_key INTEGER NOT NULL,
        active_evolution_uuid BLOB,
        PRIMARY KEY (history_key, timeline_actor, timeline_timestamp),
        CHECK (
            active_evolution_uuid IS NULL
            OR length(active_evolution_uuid) = 16
        )
    ) WITHOUT ROWID
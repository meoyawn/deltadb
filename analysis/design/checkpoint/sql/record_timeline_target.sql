INSERT INTO history_timeline_snapshot_evolution_states
                     (history_key, timeline_actor, timeline_timestamp, target_version_key)
                 VALUES (?, ?, ?, ?)
                 ON CONFLICT(history_key, timeline_actor, timeline_timestamp) DO UPDATE SET
                     target_version_key = excluded.target_version_key
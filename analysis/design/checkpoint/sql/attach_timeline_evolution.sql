UPDATE history_timeline_snapshot_evolution_states
                 SET active_evolution_uuid = ?
                 WHERE history_key = ?
                   AND timeline_actor = ?
                   AND timeline_timestamp = ?
                   AND target_version_key = ?
                   AND (
                       active_evolution_uuid IS NULL
                       OR active_evolution_uuid = ?
                   )
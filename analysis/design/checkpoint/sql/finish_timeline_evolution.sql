UPDATE history_timeline_snapshot_evolution_states
                 SET active_evolution_uuid = NULL
                 WHERE history_key = ?
                   AND active_evolution_uuid = ?
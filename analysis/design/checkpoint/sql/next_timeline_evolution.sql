SELECT state.active_evolution_uuid
             FROM history_timeline_snapshot_evolution_states AS state
             JOIN snapshot_evolution_work AS work
               ON work.evolution_uuid = state.active_evolution_uuid
             WHERE state.history_key = ?
               AND state.active_evolution_uuid IS NOT NULL
             GROUP BY state.active_evolution_uuid
             ORDER BY MIN(work.work_order)
             LIMIT 1
SELECT 1 AS present FROM history_checkpoint_satisfied_delta_ids
                 WHERE history_key = ? AND timeline_actor = ? AND timeline_timestamp = ?
                   AND actor = ? AND timestamp = ?
                 UNION ALL
                 SELECT 1 AS present FROM history_checkpoint_satisfied_versions
                 WHERE history_key = ? AND timeline_actor = ? AND timeline_timestamp = ?
                   AND INSTR(',' || version || ',', ?) > 0
                 LIMIT 1
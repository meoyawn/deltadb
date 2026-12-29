SELECT COUNT(*) AS count
                     FROM history_delta_values
                     WHERE history_key = ?
                       AND actor = ?
                       AND timestamp BETWEEN ? AND ?
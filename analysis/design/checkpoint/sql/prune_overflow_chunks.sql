DELETE FROM history_delta_value_overflow_chunks
                 WHERE history_key = ?
                   AND actor = ?
                   AND timestamp BETWEEN ? AND ?
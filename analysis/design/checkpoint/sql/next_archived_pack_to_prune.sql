SELECT sequence, delta_batch_count, delta_ranges,
                        next_delta_index_to_prune
                 FROM history_replication_archive_packs
                      INDEXED BY history_replication_archive_packs_to_prune
                 WHERE history_key = ?
                   AND generation = ?
                   AND delta_batch_count > 0
                   AND next_delta_index_to_prune IS NOT NULL
                   AND sequence <= (
                       SELECT sequence
                       FROM history_replication_archive_packs
                       WHERE history_key = ?
                         AND generation = ?
                       ORDER BY sequence DESC
                       LIMIT 1 OFFSET ?
                   )
                 ORDER BY sequence
                 LIMIT 1
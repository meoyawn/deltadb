UPDATE history_replication_archive_packs
             SET next_delta_index_to_prune = ?
             WHERE history_key = ?
               AND generation = ?
               AND sequence = ?
               AND delta_ranges = ?
               AND next_delta_index_to_prune = ?
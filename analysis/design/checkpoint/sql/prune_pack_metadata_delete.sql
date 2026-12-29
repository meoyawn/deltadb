UPDATE history_replication_archive_packs SET next_delta_index_to_prune=NULL
                 WHERE history_key=? AND generation=? AND sequence=?
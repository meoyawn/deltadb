UPDATE history_run_segments SET deltas=NULL
                     WHERE history_key=? AND actor=? AND run BETWEEN ? AND ?
                       AND offset=0 AND replication_archive_pack_sequence=? AND deltas IS NOT NULL
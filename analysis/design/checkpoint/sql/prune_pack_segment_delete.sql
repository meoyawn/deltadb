DELETE FROM history_run_segments
                         WHERE history_key=?1 AND actor=?2 AND offset>0 AND run IN (
                             SELECT run FROM history_run_segments
                             WHERE history_key=?1 AND actor=?2 AND run BETWEEN ?3 AND ?4
                               AND offset=0 AND replication_archive_pack_sequence=?5
                         )
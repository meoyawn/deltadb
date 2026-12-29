SELECT 1 AS present
                 FROM history_replication_archive_packs
                 WHERE history_key = ? AND generation = ? AND sequence = ?
CREATE INDEX IF NOT EXISTS history_replication_archive_packs_to_prune
             ON history_replication_archive_packs (history_key, generation, sequence)
             WHERE delta_batch_count > 0
               AND next_delta_index_to_prune IS NOT NULL
DELETE FROM history_checkpoint_builder_timeline_work
                 WHERE work_order = ?
                   AND history_key = ?
                   AND timeline_actor = ?
                   AND timeline_timestamp = ?
                   AND last_dirtied_by_sequence = ?
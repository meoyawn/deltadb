SELECT work_order, timeline_actor, timeline_timestamp,
                        last_dirtied_by_sequence
                 FROM history_checkpoint_builder_timeline_work
                 WHERE history_key = ?
                 ORDER BY work_order
                 LIMIT 1
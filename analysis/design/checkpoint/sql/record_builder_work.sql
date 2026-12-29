INSERT INTO history_checkpoint_builder_timeline_work
                         (history_key, timeline_actor, timeline_timestamp,
                          last_dirtied_by_sequence)
                     VALUES (?, ?, ?, ?)
                     ON CONFLICT(history_key, timeline_actor, timeline_timestamp) DO UPDATE SET
                         last_dirtied_by_sequence =
                             MAX(last_dirtied_by_sequence, excluded.last_dirtied_by_sequence)
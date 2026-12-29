INSERT INTO history_checkpoint_builder_timeline_states
                         (history_key, timeline_actor, timeline_timestamp,
                          observed_through_sequence)
                     VALUES (?, ?, ?, ?)
                     ON CONFLICT(history_key, timeline_actor, timeline_timestamp) DO UPDATE SET
                         observed_through_sequence =
                             MAX(observed_through_sequence, excluded.observed_through_sequence)
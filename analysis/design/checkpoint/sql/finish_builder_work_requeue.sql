INSERT INTO history_checkpoint_builder_timeline_work
                     (history_key, timeline_actor, timeline_timestamp, last_dirtied_by_sequence)
                 SELECT history_key, timeline_actor, timeline_timestamp,
                        observed_through_sequence
                 FROM history_checkpoint_builder_timeline_states
                 WHERE history_key = ? AND timeline_actor = ? AND timeline_timestamp = ?
UPDATE history_checkpoint_builder_timeline_states
                 SET desired_settled_through_sequence = ?
                 WHERE history_key = ?
                   AND timeline_actor = ?
                   AND timeline_timestamp = ?
                   AND observed_through_sequence = ?
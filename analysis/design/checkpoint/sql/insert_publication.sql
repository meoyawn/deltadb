INSERT INTO history_checkpoint_publications
                     (publication_uuid,
                      history_key,
                      generation,
                      timeline_actor,
                      timeline_timestamp,
                      base_version_key,
                      target_version_key,
                      replicated_through_sequence,
                      phase,
                      created_at_ms,
                      updated_at_ms)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
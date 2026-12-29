CREATE INDEX IF NOT EXISTS history_checkpoint_publications_by_history_phase_created
     ON history_checkpoint_publications (
         history_key,
         phase,
         created_at_ms,
         publication_uuid
     )
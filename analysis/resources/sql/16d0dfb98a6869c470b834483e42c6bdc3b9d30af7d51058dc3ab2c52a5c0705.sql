CREATE INDEX IF NOT EXISTS history_checkpoint_builder_timeline_work_by_history
             ON history_checkpoint_builder_timeline_work (history_key, work_order)
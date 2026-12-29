CREATE TABLE IF NOT EXISTS history_checkpoint_builder_timeline_work (
                work_order INTEGER PRIMARY KEY AUTOINCREMENT,
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                last_dirtied_by_sequence INTEGER NOT NULL,
                UNIQUE (history_key, timeline_actor, timeline_timestamp),
                CHECK (last_dirtied_by_sequence >= 0)
            )
CREATE TABLE IF NOT EXISTS history_checkpoint_encoding_plan_items (
        publication_uuid BLOB NOT NULL,
        item_kind INTEGER NOT NULL,
        item_id BLOB NOT NULL,
        sort_key BLOB NOT NULL,
        reuses_base_item INTEGER NOT NULL,
        PRIMARY KEY (publication_uuid, item_kind, item_id),
        UNIQUE (publication_uuid, item_kind, sort_key),
        CHECK (length(publication_uuid) = 16),
        CHECK (item_kind IN (0, 1, 2, 3)),
        CHECK (reuses_base_item IN (0, 1))
    ) WITHOUT ROWID
CREATE TABLE IF NOT EXISTS history_checkpoint_encoding_plans (
        publication_uuid BLOB PRIMARY KEY,
        history_key INTEGER NOT NULL,
        base_version BLOB NOT NULL,
        target_version BLOB NOT NULL,
        section INTEGER NOT NULL,
        cursor BLOB NOT NULL,
        planned_item_count INTEGER NOT NULL,
        layout INTEGER NOT NULL DEFAULT 0,
        planned_page_count INTEGER NOT NULL DEFAULT 0,
        CHECK (length(publication_uuid) = 16),
        CHECK (section IN (0, 1, 2, 3, 4)),
        CHECK (planned_item_count >= 0),
        CHECK (layout IN (0, 1)),
        CHECK (planned_page_count >= 0)
    ) WITHOUT ROWID
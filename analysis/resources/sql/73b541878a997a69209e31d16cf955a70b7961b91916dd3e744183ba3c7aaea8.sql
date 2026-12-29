CREATE TABLE IF NOT EXISTS history_checkpoint_object_pages (
        publication_uuid BLOB NOT NULL,
        item_kind INTEGER NOT NULL,
        page_index INTEGER NOT NULL,
        entry_count INTEGER NOT NULL,
        encoded_entry_count INTEGER NOT NULL,
        spool_uuid BLOB,
        entries BLOB NOT NULL,
        PRIMARY KEY (publication_uuid, item_kind, page_index),
        CHECK (length(publication_uuid) = 16),
        CHECK (item_kind IN (0, 1)),
        CHECK (page_index >= 0),
        CHECK (entry_count > 0),
        CHECK (encoded_entry_count >= 0 AND encoded_entry_count <= entry_count),
        CHECK (spool_uuid IS NULL OR length(spool_uuid) = 16)
    ) WITHOUT ROWID
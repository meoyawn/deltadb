CREATE TABLE IF NOT EXISTS history_checkpoint_encoded_objects (
        publication_uuid BLOB NOT NULL,
        item_kind INTEGER NOT NULL,
        item_id BLOB NOT NULL,
        sort_key BLOB NOT NULL,
        oid BLOB NOT NULL,
        spool_uuid BLOB,
        encoded_byte_len INTEGER NOT NULL,
        PRIMARY KEY (publication_uuid, item_kind, item_id),
        UNIQUE (publication_uuid, item_kind, sort_key),
        CHECK (length(publication_uuid) = 16),
        CHECK (item_kind IN (0, 1, 2, 3)),
        CHECK (length(oid) = 20),
        CHECK (spool_uuid IS NULL OR length(spool_uuid) = 16),
        CHECK (encoded_byte_len >= 0)
    ) WITHOUT ROWID
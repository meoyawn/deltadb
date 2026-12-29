CREATE TABLE IF NOT EXISTS history_checkpoint_encoded_roots (
        publication_uuid BLOB PRIMARY KEY,
        oid BLOB NOT NULL,
        spool_uuid BLOB NOT NULL,
        encoded_byte_len INTEGER NOT NULL,
        CHECK (length(publication_uuid) = 16),
        CHECK (length(oid) = 20),
        CHECK (length(spool_uuid) = 16),
        CHECK (encoded_byte_len >= 0)
    ) WITHOUT ROWID
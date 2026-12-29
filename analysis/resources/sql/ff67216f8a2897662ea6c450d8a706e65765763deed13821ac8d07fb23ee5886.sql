CREATE TABLE IF NOT EXISTS history_checkpoint_accepted_catalogs (
        history_key INTEGER NOT NULL,
        timeline_id BLOB NOT NULL,
        publication_uuid BLOB NOT NULL,
        target_version BLOB NOT NULL,
        PRIMARY KEY (history_key, timeline_id),
        UNIQUE (publication_uuid),
        CHECK (length(publication_uuid) = 16)
    ) WITHOUT ROWID
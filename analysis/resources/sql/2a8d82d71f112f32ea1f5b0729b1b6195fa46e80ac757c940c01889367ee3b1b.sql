CREATE TABLE IF NOT EXISTS history_checkpoint_uploaded_location_pages (
        publication_uuid BLOB NOT NULL,
        page_index INTEGER NOT NULL,
        locations BLOB NOT NULL,
        PRIMARY KEY (publication_uuid, page_index),
        CHECK (length(publication_uuid) = 16),
        CHECK (page_index >= 0),
        CHECK (length(locations) <= 1000000)
    ) WITHOUT ROWID
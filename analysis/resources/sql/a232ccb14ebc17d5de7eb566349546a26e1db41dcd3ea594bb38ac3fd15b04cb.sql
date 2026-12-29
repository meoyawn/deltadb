CREATE TABLE IF NOT EXISTS local_history_blobs (
                history_key INTEGER NOT NULL,
                oid BLOB NOT NULL,
                contents BLOB NOT NULL,
                pending_upload INTEGER NOT NULL,
                PRIMARY KEY (history_key, oid)
            )
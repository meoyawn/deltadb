CREATE TABLE nodes (
            id INTEGER PRIMARY KEY,
            refcount INTEGER NOT NULL DEFAULT 1,
            type TEXT NOT NULL,
            data BLOB NOT NULL,
            chunk_count INTEGER NOT NULL DEFAULT 1
        )
CREATE TABLE roots (
            id BLOB PRIMARY KEY,
            type TEXT NOT NULL,
            data BLOB NOT NULL,
            saved BOOLEAN NOT NULL DEFAULT TRUE
        )
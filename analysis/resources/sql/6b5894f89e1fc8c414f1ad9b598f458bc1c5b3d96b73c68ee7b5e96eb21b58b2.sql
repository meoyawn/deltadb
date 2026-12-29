CREATE TABLE IF NOT EXISTS history_checkpoint_encoded_worktree_files (
        publication_uuid BLOB NOT NULL,
        worktree_id BLOB NOT NULL,
        inode_id BLOB NOT NULL,
        oid BLOB NOT NULL,
        spool_uuid BLOB,
        encoded_byte_len INTEGER NOT NULL,
        PRIMARY KEY (publication_uuid, worktree_id, inode_id),
        CHECK (length(publication_uuid) = 16),
        CHECK (length(oid) = 20),
        CHECK (spool_uuid IS NULL OR length(spool_uuid) = 16),
        CHECK (encoded_byte_len >= 0)
    ) WITHOUT ROWID
CREATE TABLE IF NOT EXISTS history_run_segments (
        history_key INTEGER NOT NULL, actor INTEGER NOT NULL, run INTEGER NOT NULL,
        offset INTEGER NOT NULL,
        end_timestamp INTEGER, batch_count INTEGER, byte_count INTEGER,
        replication_archive_pack_sequence INTEGER,
        deltas BLOB CHECK(length(deltas) <= 1000000),
        CHECK (
            (offset=0 AND end_timestamp IS NOT NULL AND end_timestamp>=run
                AND batch_count IS NOT NULL AND batch_count>0
                AND byte_count IS NOT NULL AND byte_count>0)
            OR
            (offset>0 AND deltas IS NOT NULL AND end_timestamp IS NULL
                AND batch_count IS NULL AND byte_count IS NULL
                AND replication_archive_pack_sequence IS NULL)
        ),
        PRIMARY KEY(history_key, actor, run, offset)
    ) WITHOUT ROWID
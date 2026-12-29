CREATE INDEX IF NOT EXISTS local_history_blobs_pending
             ON local_history_blobs (history_key, oid) WHERE pending_upload = 1
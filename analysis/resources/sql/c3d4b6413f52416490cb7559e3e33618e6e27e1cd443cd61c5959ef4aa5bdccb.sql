CREATE TABLE IF NOT EXISTS history_timeline_sync_states (
                history_key INTEGER NOT NULL,
                timeline_actor INTEGER NOT NULL,
                timeline_timestamp INTEGER NOT NULL,
                sync_status INTEGER NOT NULL,
                rejected_delta_actor INTEGER,
                rejected_delta_timestamp INTEGER,
                unknown_sync_status BLOB,
                -- `flagged_at_ms` and `cause` date and explain a rejection so a
                -- flag re-published in a later session still identifies its
                -- incident; `rejection_diagnostics` is the versioned
                -- `HistoryRejectionDiagnostics` captured with it.
                flagged_at_ms INTEGER,
                cause INTEGER,
                rejection_diagnostics BLOB,
                PRIMARY KEY (history_key, timeline_actor, timeline_timestamp)
            ) WITHOUT ROWID
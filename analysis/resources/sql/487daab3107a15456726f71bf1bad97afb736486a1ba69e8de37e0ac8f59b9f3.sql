CREATE TABLE IF NOT EXISTS histories (
                history_key INTEGER PRIMARY KEY,
                history_uuid BLOB NOT NULL UNIQUE,
                max_timestamp INTEGER NOT NULL DEFAULT 0,
                epoch_count INTEGER NOT NULL DEFAULT 0,
                run_format INTEGER NOT NULL DEFAULT 0,
                -- Runtime scalar state. `sync_status` is a discriminant
                -- (0 = editable, 1 = requires-reload, 2 = unknown fallback).
                -- `rejected_delta_{actor,timestamp}` carry the requires-reload
                -- delta id when present; `unknown_sync_status` carries an
                -- unrecognized status's verbatim bytes. Versions are encoded
                -- text (see `encode_version_text`).
                -- `requires_reload_flagged_at_ms` and `requires_reload_cause`
                -- date and explain a requires-reload flag so a re-published one
                -- is still attributable to the incident that raised it.
                sync_status INTEGER NOT NULL DEFAULT 0,
                rejected_delta_actor INTEGER,
                rejected_delta_timestamp INTEGER,
                rejected_timeline_actor INTEGER,
                rejected_timeline_timestamp INTEGER,
                unknown_sync_status BLOB,
                requires_reload_flagged_at_ms INTEGER,
                requires_reload_cause INTEGER,
                rejection_diagnostics BLOB,
                concurrency_cutoff_version TEXT NOT NULL DEFAULT '',
                head_version TEXT NOT NULL DEFAULT '',
                last_epoch_began_at_ms INTEGER NOT NULL DEFAULT 0,
                ever_shared BOOLEAN NOT NULL DEFAULT FALSE
            )
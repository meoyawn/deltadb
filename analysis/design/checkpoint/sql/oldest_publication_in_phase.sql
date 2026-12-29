SELECT publication.publication_uuid,
                    publication.generation,
                    publication.timeline_actor,
                    publication.timeline_timestamp,
                    base_version.version AS base_version,
                    target_version.version AS target_version,
                    publication.replicated_through_sequence,
                    publication.phase,
                    publication.created_at_ms,
                    publication.updated_at_ms
             FROM history_checkpoint_publications AS publication
             JOIN history_versions AS base_version
               ON base_version.history_key = publication.history_key
              AND base_version.version_key = publication.base_version_key
             JOIN history_versions AS target_version
               ON target_version.history_key = publication.history_key
              AND target_version.version_key = publication.target_version_key
             WHERE publication.history_key = ?
               AND publication.phase = ?
             ORDER BY publication.created_at_ms, publication.publication_uuid
             LIMIT 1
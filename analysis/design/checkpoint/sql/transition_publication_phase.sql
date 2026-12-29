UPDATE history_checkpoint_publications
             SET phase = ?, updated_at_ms = ?
             WHERE publication_uuid = ? AND phase = ?
             RETURNING publication_uuid
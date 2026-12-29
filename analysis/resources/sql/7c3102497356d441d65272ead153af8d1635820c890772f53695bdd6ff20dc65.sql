CREATE TABLE IF NOT EXISTS app_acp_session_bindings (
            thread_id TEXT NOT NULL,
            agent_id TEXT NOT NULL,
            session_id TEXT NOT NULL,
            state_json TEXT NOT NULL,
            PRIMARY KEY (thread_id, agent_id)
        )
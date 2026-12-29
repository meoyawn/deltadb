CREATE INDEX IF NOT EXISTS app_threads_sidebar
         ON app_threads(workspace_id, archived, thread_index)
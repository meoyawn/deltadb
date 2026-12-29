CREATE TABLE IF NOT EXISTS app_recorded_streams (
            destination TEXT NOT NULL, source TEXT NOT NULL, session TEXT NOT NULL,
            next_sequence INTEGER NOT NULL, producer_actor TEXT NOT NULL,
            PRIMARY KEY (destination, source, session))
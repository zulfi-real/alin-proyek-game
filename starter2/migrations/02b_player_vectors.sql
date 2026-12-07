CREATE TABLE player_vectors (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    item_id INTEGER NOT NULL,
    label TEXT NOT NULL,
    x REAL NOT NULL,
    y REAL NOT NULL,
    UNIQUE (user_id, item_id)
);

ALTER TABLE player_saves
ADD COLUMN bridge_open INTEGER NOT NULL DEFAULT 0 CHECK (bridge_open IN (0, 1));

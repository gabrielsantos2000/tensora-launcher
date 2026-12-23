CREATE TABLE xp_events (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL,
    origin TEXT NOT NULL,
    points INTEGER NOT NULL,
    at INTEGER NOT NULL,
    UNIQUE (kind, origin)
);

CREATE TABLE achievements (
    id TEXT PRIMARY KEY,
    unlocked_at INTEGER NOT NULL
);

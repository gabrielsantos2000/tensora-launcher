CREATE TABLE projects (
    id INTEGER PRIMARY KEY,
    full_name TEXT NOT NULL,
    description TEXT,
    language TEXT,
    path TEXT NOT NULL UNIQUE,
    cloned_at INTEGER NOT NULL,
    last_used_at INTEGER
);
CREATE TABLE settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

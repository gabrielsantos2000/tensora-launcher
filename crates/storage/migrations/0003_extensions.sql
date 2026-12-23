CREATE TABLE extensions (
    id INTEGER PRIMARY KEY,
    source TEXT NOT NULL,
    commit_id TEXT NOT NULL,
    name TEXT NOT NULL,
    dir TEXT NOT NULL,
    agents TEXT NOT NULL,
    project_path TEXT,
    path TEXT NOT NULL UNIQUE,
    files TEXT NOT NULL,
    installed_at INTEGER NOT NULL
);

CREATE TABLE plugins (
    id INTEGER PRIMARY KEY,
    source TEXT NOT NULL,
    commit_id TEXT NOT NULL,
    plugin_id TEXT NOT NULL,
    project_path TEXT NOT NULL DEFAULT '',
    files TEXT NOT NULL,
    installed_at INTEGER NOT NULL,
    UNIQUE (plugin_id, project_path)
);

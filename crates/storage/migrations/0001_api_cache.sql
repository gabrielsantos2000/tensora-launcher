CREATE TABLE api_cache (
    key TEXT PRIMARY KEY NOT NULL,
    body TEXT NOT NULL,
    etag TEXT,
    fetched_at INTEGER NOT NULL
);

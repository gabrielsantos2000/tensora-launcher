-- `repo` guarda o cartão em JSON, para a lista abrir sem internet.
CREATE TABLE favorites (
    full_name TEXT PRIMARY KEY NOT NULL COLLATE NOCASE,
    repo TEXT NOT NULL,
    added_at INTEGER NOT NULL
);

CREATE TABLE collections (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);

-- Sem ligação com `favorites`: favoritar de novo devolve o projeto às coleções.
CREATE TABLE collection_items (
    collection_id INTEGER NOT NULL REFERENCES collections (id) ON DELETE CASCADE,
    full_name TEXT NOT NULL COLLATE NOCASE,
    PRIMARY KEY (collection_id, full_name)
);

-- Última versão de cada projeto. `tag` vazia: o projeto não publica versões.
CREATE TABLE releases (
    full_name TEXT PRIMARY KEY NOT NULL COLLATE NOCASE,
    tag TEXT,
    title TEXT,
    url TEXT,
    notes TEXT,
    published_at TEXT,
    etag TEXT,
    checked_at INTEGER NOT NULL,
    seen INTEGER NOT NULL DEFAULT 1
);

-- Projetos com novidades acompanhadas.
CREATE VIEW watched AS
SELECT full_name FROM favorites UNION SELECT full_name FROM projects;

-- Conversas do assistente. `turns` guarda as perguntas e respostas em JSON.
CREATE TABLE chats (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    turns TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

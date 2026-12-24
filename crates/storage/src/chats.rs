//! Histórico do assistente.

use crate::{Error, Storage};

/// As mais antigas saem quando o limite é passado.
const KEEP: i64 = 100;

#[derive(Debug, PartialEq, sqlx::FromRow)]
pub struct ChatRow {
    pub id: i64,
    pub title: String,
    pub updated_at: i64,
}

impl Storage {
    /// Mais recentes primeiro.
    pub async fn chats(&self) -> Result<Vec<ChatRow>, Error> {
        sqlx::query_as("SELECT id, title, updated_at FROM chats ORDER BY updated_at DESC, id DESC")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn chat(&self, id: i64) -> Result<Option<String>, Error> {
        sqlx::query_scalar("SELECT turns FROM chats WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn chat_add(&self, title: &str, turns: &str, now: i64) -> Result<i64, Error> {
        let id = sqlx::query_scalar(
            "INSERT INTO chats (title, turns, updated_at) VALUES (?, ?, ?) RETURNING id",
        )
        .bind(title)
        .bind(turns)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;
        sqlx::query(
            "DELETE FROM chats WHERE id NOT IN
             (SELECT id FROM chats ORDER BY updated_at DESC, id DESC LIMIT ?)",
        )
        .bind(KEEP)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    /// `false` se a conversa já foi apagada.
    pub async fn chat_update(&self, id: i64, turns: &str, now: i64) -> Result<bool, Error> {
        let result = sqlx::query("UPDATE chats SET turns = ?, updated_at = ? WHERE id = ?")
            .bind(turns)
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    /// Sem `id`, apaga todas.
    pub async fn chat_remove(&self, id: Option<i64>) -> Result<(), Error> {
        sqlx::query("DELETE FROM chats WHERE ?1 IS NULL OR id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn guarda_as_mais_recentes() {
        let db = Storage::in_memory().await.unwrap();
        let first = db.chat_add("um", "[1]", 1).await.unwrap();
        let second = db.chat_add("dois", "[2]", 2).await.unwrap();
        assert!(db.chat_update(first, "[3]", 3).await.unwrap());
        assert_eq!(db.chats().await.unwrap()[0].id, first);
        assert_eq!(db.chat(first).await.unwrap().as_deref(), Some("[3]"));

        for i in 0..99 {
            db.chat_add("outra", "[]", 10 + i).await.unwrap();
        }
        assert_eq!(db.chats().await.unwrap().len(), 100);
        assert_eq!(db.chat(second).await.unwrap(), None);
        assert!(!db.chat_update(second, "[]", 200).await.unwrap());

        db.chat_remove(Some(first)).await.unwrap();
        assert_eq!(db.chats().await.unwrap().len(), 99);
        db.chat_remove(None).await.unwrap();
        assert!(db.chats().await.unwrap().is_empty());
    }
}

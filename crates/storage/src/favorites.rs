//! Favoritos e coleções.

use crate::{Error, Storage};

#[derive(Debug, sqlx::FromRow)]
pub struct FavoriteRow {
    pub full_name: String,
    pub repo: String,
    pub added_at: i64,
}

impl Storage {
    /// Repetir atualiza os dados do cartão e mantém a data.
    pub async fn favorite_put(&self, full_name: &str, repo: &str, now: i64) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO favorites VALUES (?, ?, ?)
             ON CONFLICT (full_name) DO UPDATE SET repo = excluded.repo",
        )
        .bind(full_name)
        .bind(repo)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn favorite_remove(&self, full_name: &str) -> Result<(), Error> {
        sqlx::query("DELETE FROM favorites WHERE full_name = ?")
            .bind(full_name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Mais recentes primeiro.
    pub async fn favorites(&self) -> Result<Vec<FavoriteRow>, Error> {
        sqlx::query_as("SELECT * FROM favorites ORDER BY added_at DESC, rowid DESC")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn collections(&self) -> Result<Vec<(i64, String)>, Error> {
        sqlx::query_as("SELECT id, name FROM collections ORDER BY name")
            .fetch_all(&self.pool)
            .await
    }

    /// Pares de coleção e projeto.
    pub async fn collection_items(&self) -> Result<Vec<(i64, String)>, Error> {
        sqlx::query_as("SELECT collection_id, full_name FROM collection_items")
            .fetch_all(&self.pool)
            .await
    }

    /// `None` se já houver uma coleção com o nome.
    pub async fn collection_add(&self, name: &str) -> Result<Option<i64>, Error> {
        sqlx::query_scalar("INSERT OR IGNORE INTO collections (name) VALUES (?) RETURNING id")
            .bind(name)
            .fetch_optional(&self.pool)
            .await
    }

    /// `false` se já houver outra coleção com o nome.
    pub async fn collection_rename(&self, id: i64, name: &str) -> Result<bool, Error> {
        let result = sqlx::query("UPDATE OR IGNORE collections SET name = ? WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn collection_remove(&self, id: i64) -> Result<(), Error> {
        sqlx::query("DELETE FROM collections WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn collection_set(&self, id: i64, full_name: &str, on: bool) -> Result<(), Error> {
        let sql = match on {
            true => "INSERT OR IGNORE INTO collection_items VALUES (?, ?)",
            false => "DELETE FROM collection_items WHERE collection_id = ? AND full_name = ?",
        };
        sqlx::query(sql)
            .bind(id)
            .bind(full_name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn colecoes_sobrevivem_a_desfavoritar() {
        let db = Storage::in_memory().await.unwrap();
        db.favorite_put("a/b", "1", 10).await.unwrap();
        db.favorite_put("A/B", "2", 20).await.unwrap();
        let list = db.favorites().await.unwrap();
        assert_eq!(
            (list.len(), list[0].repo.as_str(), list[0].added_at),
            (1, "2", 10)
        );

        let id = db.collection_add("Jogos").await.unwrap().unwrap();
        assert_eq!(db.collection_add("jogos").await.unwrap(), None);
        let other = db.collection_add("Web").await.unwrap().unwrap();
        assert!(!db.collection_rename(other, "JOGOS").await.unwrap());
        assert!(db.collection_rename(id, "Games").await.unwrap());

        db.collection_set(id, "a/b", true).await.unwrap();
        db.favorite_remove("a/b").await.unwrap();
        assert_eq!(db.collection_items().await.unwrap().len(), 1);
        db.collection_remove(id).await.unwrap();
        assert!(db.collection_items().await.unwrap().is_empty());
    }
}

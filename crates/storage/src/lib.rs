//! Banco local SQLite.

mod chats;
mod extensions;
mod favorites;
mod plugins;
mod progress;
mod releases;

use std::path::Path;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use tensora_domain::Project;

pub use chats::ChatRow;
pub use extensions::ExtensionRow;
pub use favorites::FavoriteRow;
pub use plugins::PluginRow;
pub use progress::XpEvent;
pub use releases::ReleaseRow;

pub type Error = sqlx::Error;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct CacheEntry {
    pub body: String,
    pub etag: Option<String>,
    pub fetched_at: i64,
}

#[derive(Debug, Clone)]
pub struct NewProject {
    pub full_name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub path: String,
    pub cloned_at: i64,
}

#[derive(sqlx::FromRow)]
struct ProjectRow {
    id: i64,
    full_name: String,
    description: Option<String>,
    language: Option<String>,
    path: String,
    cloned_at: i64,
    last_used_at: Option<i64>,
}

impl From<ProjectRow> for Project {
    fn from(row: ProjectRow) -> Self {
        Self {
            id: row.id,
            full_name: row.full_name,
            description: row.description,
            language: row.language,
            path: row.path,
            cloned_at: row.cloned_at,
            last_used_at: row.last_used_at,
        }
    }
}

pub struct Storage {
    pool: SqlitePool,
}

impl Storage {
    pub async fn open(path: &Path) -> Result<Self, Error> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true);
        Self::connect(SqlitePoolOptions::new(), options).await
    }

    /// Banco temporário para testes. Uma conexão só, pois cada uma teria o seu banco.
    pub async fn in_memory() -> Result<Self, Error> {
        let options = SqliteConnectOptions::new().in_memory(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .idle_timeout(None)
            .max_lifetime(None);
        Self::connect(pool, options).await
    }

    async fn connect(
        pool: SqlitePoolOptions,
        options: SqliteConnectOptions,
    ) -> Result<Self, Error> {
        let pool = pool.connect_with(options).await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn cache_get(&self, key: &str) -> Result<Option<CacheEntry>, Error> {
        sqlx::query_as("SELECT body, etag, fetched_at FROM api_cache WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn cache_put(&self, key: &str, entry: &CacheEntry) -> Result<(), Error> {
        sqlx::query(
            "INSERT OR REPLACE INTO api_cache (key, body, etag, fetched_at) VALUES (?, ?, ?, ?)",
        )
        .bind(key)
        .bind(&entry.body)
        .bind(&entry.etag)
        .bind(entry.fetched_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn cache_delete_before(&self, timestamp: i64) -> Result<(), Error> {
        sqlx::query("DELETE FROM api_cache WHERE fetched_at < ?")
            .bind(timestamp)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

impl Storage {
    /// Se a pasta já constava (apagada por fora e clonada de novo), substitui o registro.
    pub async fn project_add(&self, project: &NewProject) -> Result<Project, Error> {
        let row: ProjectRow = sqlx::query_as(
            "INSERT OR REPLACE INTO projects (full_name, description, language, path, cloned_at)
             VALUES (?, ?, ?, ?, ?) RETURNING *",
        )
        .bind(&project.full_name)
        .bind(&project.description)
        .bind(&project.language)
        .bind(&project.path)
        .bind(project.cloned_at)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into())
    }

    pub async fn project(&self, id: i64) -> Result<Project, Error> {
        let row: ProjectRow = sqlx::query_as("SELECT * FROM projects WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;
        Ok(row.into())
    }

    /// Mais recentes primeiro, por uso ou clonagem.
    pub async fn projects(&self) -> Result<Vec<Project>, Error> {
        let rows: Vec<ProjectRow> = sqlx::query_as(
            "SELECT * FROM projects ORDER BY COALESCE(last_used_at, cloned_at) DESC, id DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(Project::from).collect())
    }

    pub async fn project_used(&self, id: i64, now: i64) -> Result<(), Error> {
        sqlx::query("UPDATE projects SET last_used_at = ? WHERE id = ?")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn project_remove(&self, id: i64) -> Result<(), Error> {
        sqlx::query("DELETE FROM projects WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn setting(&self, key: &str) -> Result<Option<String>, Error> {
        sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn setting_put(&self, key: &str, value: &str) -> Result<(), Error> {
        sqlx::query("INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)")
            .bind(key)
            .bind(value)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn biblioteca_ordena_por_uso_e_nao_duplica_pasta() {
        let db = Storage::in_memory().await.unwrap();
        let new = |path: &str, cloned_at| NewProject {
            full_name: "a/b".into(),
            description: None,
            language: None,
            path: path.into(),
            cloned_at,
        };
        let old = db.project_add(&new("x", 1)).await.unwrap();
        db.project_add(&new("y", 2)).await.unwrap();
        db.project_used(old.id, 3).await.unwrap();
        let paths = |list: Vec<Project>| list.into_iter().map(|p| p.path).collect::<Vec<_>>();
        assert_eq!(paths(db.projects().await.unwrap()), ["x", "y"]);
        db.project_add(&new("x", 4)).await.unwrap();
        assert_eq!(db.projects().await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn grava_substitui_e_expira() {
        let db = Storage::in_memory().await.unwrap();
        let mut entry = CacheEntry {
            body: "a".into(),
            etag: None,
            fetched_at: 10,
        };
        db.cache_put("k", &entry).await.unwrap();
        entry.body = "b".into();
        db.cache_put("k", &entry).await.unwrap();
        assert_eq!(db.cache_get("k").await.unwrap(), Some(entry));
        db.cache_delete_before(11).await.unwrap();
        assert_eq!(db.cache_get("k").await.unwrap(), None);
    }
}

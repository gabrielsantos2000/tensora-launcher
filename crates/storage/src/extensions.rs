use crate::{Error, Storage};

/// Skill instalada pelo Tensora. `agents` e `files` são JSON montado por quem chama.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ExtensionRow {
    #[sqlx(default)]
    pub id: i64,
    pub source: String,
    pub commit_id: String,
    pub name: String,
    pub dir: String,
    pub agents: String,
    pub project_path: Option<String>,
    pub path: String,
    pub files: String,
    pub installed_at: i64,
}

impl Storage {
    pub async fn extensions(&self) -> Result<Vec<ExtensionRow>, Error> {
        sqlx::query_as("SELECT * FROM extensions ORDER BY source, name, path")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn extension(&self, id: i64) -> Result<ExtensionRow, Error> {
        sqlx::query_as("SELECT * FROM extensions WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    /// Grava todas ou nenhuma. A mesma pasta mantém o mesmo registro.
    pub async fn extensions_put(&self, rows: &[ExtensionRow]) -> Result<(), Error> {
        let mut transaction = self.pool.begin().await?;
        for row in rows {
            sqlx::query(
                "INSERT INTO extensions
                 (source, commit_id, name, dir, agents, project_path, path, files, installed_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT (path) DO UPDATE SET source = excluded.source,
                 commit_id = excluded.commit_id, name = excluded.name, dir = excluded.dir,
                 agents = excluded.agents, project_path = excluded.project_path,
                 files = excluded.files, installed_at = excluded.installed_at",
            )
            .bind(&row.source)
            .bind(&row.commit_id)
            .bind(&row.name)
            .bind(&row.dir)
            .bind(&row.agents)
            .bind(&row.project_path)
            .bind(&row.path)
            .bind(&row.files)
            .bind(row.installed_at)
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await
    }

    pub async fn extension_remove(&self, id: i64) -> Result<(), Error> {
        sqlx::query("DELETE FROM extensions WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

use crate::{Error, Storage};

/// Plugin do Claude Code instalado pelo Tensora.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PluginRow {
    pub id: i64,
    pub source: String,
    pub commit_id: String,
    /// `plugin@catalogo`
    pub plugin_id: String,
    /// Vazio quando vale para todos os projetos.
    pub project_path: String,
    pub files: String,
    pub installed_at: i64,
}

impl Storage {
    pub async fn plugins(&self) -> Result<Vec<PluginRow>, Error> {
        sqlx::query_as("SELECT * FROM plugins ORDER BY source, plugin_id, project_path")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn plugin(&self, id: i64) -> Result<PluginRow, Error> {
        sqlx::query_as("SELECT * FROM plugins WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    /// Ignora `id`: o mesmo plugin no mesmo alcance mantém o registro.
    pub async fn plugin_put(&self, row: &PluginRow) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO plugins (source, commit_id, plugin_id, project_path, files, installed_at)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT (plugin_id, project_path) DO UPDATE SET source = excluded.source,
             commit_id = excluded.commit_id, files = excluded.files,
             installed_at = excluded.installed_at",
        )
        .bind(&row.source)
        .bind(&row.commit_id)
        .bind(&row.plugin_id)
        .bind(&row.project_path)
        .bind(&row.files)
        .bind(row.installed_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn plugin_remove(&self, id: i64) -> Result<(), Error> {
        sqlx::query("DELETE FROM plugins WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

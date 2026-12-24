//! Última versão publicada pelos projetos acompanhados: clonados e favoritos.

use tensora_domain::ReleaseNotes;

use crate::{Error, Storage};

#[derive(Debug, sqlx::FromRow)]
pub struct ReleaseRow {
    pub full_name: String,
    pub tag: String,
    pub title: Option<String>,
    pub url: String,
    pub notes: String,
    pub published_at: Option<String>,
    pub seen: bool,
}

impl Storage {
    /// Projetos sem consulta desde `before`, os mais atrasados primeiro, com o ETag guardado.
    pub async fn releases_due(
        &self,
        before: i64,
        limit: u32,
    ) -> Result<Vec<(String, Option<String>)>, Error> {
        sqlx::query_as(
            "SELECT w.full_name, r.etag FROM watched w
             LEFT JOIN releases r ON r.full_name = w.full_name
             WHERE COALESCE(r.checked_at, 0) <= ? ORDER BY COALESCE(r.checked_at, 0) LIMIT ?",
        )
        .bind(before)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn release_checked(&self, full_name: &str, now: i64) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO releases (full_name, checked_at) VALUES (?, ?)
             ON CONFLICT (full_name) DO UPDATE SET checked_at = excluded.checked_at",
        )
        .bind(full_name)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// A primeira versão conhecida é só o ponto de partida; as seguintes entram como não vistas.
    pub async fn release_put(
        &self,
        full_name: &str,
        release: &ReleaseNotes,
        etag: Option<&str>,
        now: i64,
    ) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO releases (full_name, tag, title, url, notes, published_at, etag, checked_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (full_name) DO UPDATE SET
                seen = CASE WHEN tag IS excluded.tag THEN seen ELSE 0 END,
                tag = excluded.tag, title = excluded.title, url = excluded.url,
                notes = excluded.notes, published_at = excluded.published_at,
                etag = excluded.etag, checked_at = excluded.checked_at",
        )
        .bind(full_name)
        .bind(&release.tag)
        .bind(&release.title)
        .bind(&release.url)
        .bind(&release.notes)
        .bind(&release.published_at)
        .bind(etag)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Mais recentes primeiro, só dos projetos ainda acompanhados.
    pub async fn releases(&self) -> Result<Vec<ReleaseRow>, Error> {
        sqlx::query_as(
            "SELECT full_name, tag, title, url, notes, published_at, seen FROM releases
             WHERE tag IS NOT NULL AND full_name IN (SELECT full_name FROM watched)
             ORDER BY published_at DESC LIMIT 100",
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn releases_seen(&self) -> Result<(), Error> {
        sqlx::query("UPDATE releases SET seen = 1 WHERE seen = 0")
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str) -> ReleaseNotes {
        ReleaseNotes {
            tag: tag.into(),
            title: None,
            url: "u".into(),
            notes: "n".into(),
            published_at: None,
        }
    }

    #[tokio::test]
    async fn so_avisa_das_versoes_depois_da_primeira() {
        let db = Storage::in_memory().await.unwrap();
        db.favorite_put("a/b", "{}", 1).await.unwrap();
        db.favorite_put("c/d", "{}", 2).await.unwrap();
        assert_eq!(db.releases_due(0, 9).await.unwrap().len(), 2);
        let seen = async || db.releases().await.unwrap()[0].seen;

        db.release_put("a/b", &release("v1"), Some("e"), 10)
            .await
            .unwrap();
        assert!(seen().await);
        db.release_put("a/b", &release("v2"), None, 11)
            .await
            .unwrap();
        assert!(!seen().await);
        db.release_put("a/b", &release("v2"), None, 12)
            .await
            .unwrap();
        assert!(!seen().await);
        db.releases_seen().await.unwrap();
        assert!(seen().await);

        // Projeto que ainda não publicava versões passa a publicar.
        db.release_checked("c/d", 13).await.unwrap();
        assert_eq!(db.releases().await.unwrap().len(), 1);
        db.release_put("c/d", &release("v1"), None, 14)
            .await
            .unwrap();
        assert!(db.releases().await.unwrap().iter().any(|r| !r.seen));

        assert_eq!(db.releases_due(12, 9).await.unwrap()[0].0, "a/b");
        db.favorite_remove("a/b").await.unwrap();
        assert_eq!(db.releases().await.unwrap().len(), 1);
    }
}

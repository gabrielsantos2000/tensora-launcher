use crate::{Error, Storage};

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct XpEvent {
    pub kind: String,
    pub origin: String,
    pub points: i64,
    pub at: i64,
}

impl Storage {
    /// Registra algo feito pela primeira vez e devolve os pontos ganhos.
    ///
    /// Acima do limite diário o evento conta para conquistas, mas vale 0. Se for repetido em outro
    /// dia, recebe os pontos. O dia é o do relógio local.
    pub async fn xp_record(&self, event: &XpEvent, per_day: u32) -> Result<i64, Error> {
        let points: Option<i64> = sqlx::query_scalar(
            "INSERT INTO xp_events (kind, origin, points, at)
             VALUES (?1, ?2, CASE WHEN (
                 SELECT COUNT(*) FROM xp_events WHERE kind = ?1 AND points > 0
                 AND date(at, 'unixepoch', 'localtime') = date(?4, 'unixepoch', 'localtime')
             ) < ?5 THEN ?3 ELSE 0 END, ?4)
             ON CONFLICT (kind, origin) DO UPDATE SET points = excluded.points, at = excluded.at
             WHERE xp_events.points = 0 AND excluded.points > 0
             RETURNING points",
        )
        .bind(&event.kind)
        .bind(&event.origin)
        .bind(event.points)
        .bind(event.at)
        .bind(per_day)
        .fetch_optional(&self.pool)
        .await?;
        Ok(points.unwrap_or(0))
    }

    pub async fn xp_total(&self) -> Result<i64, Error> {
        sqlx::query_scalar("SELECT COALESCE(SUM(points), 0) FROM xp_events")
            .fetch_one(&self.pool)
            .await
    }

    pub async fn xp_count(&self, kind: &str) -> Result<i64, Error> {
        sqlx::query_scalar("SELECT COUNT(*) FROM xp_events WHERE kind = ?")
            .bind(kind)
            .fetch_one(&self.pool)
            .await
    }

    /// Últimos ganhos, do mais novo para o mais antigo.
    pub async fn xp_recent(&self, limit: u32) -> Result<Vec<XpEvent>, Error> {
        sqlx::query_as(
            "SELECT kind, origin, points, at FROM xp_events WHERE points > 0
             ORDER BY at DESC, id DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn achievements(&self) -> Result<Vec<(String, i64)>, Error> {
        sqlx::query_as("SELECT id, unlocked_at FROM achievements")
            .fetch_all(&self.pool)
            .await
    }

    /// `true` só na primeira vez.
    pub async fn achievement_unlock(&self, id: &str, now: i64) -> Result<bool, Error> {
        let result = sqlx::query("INSERT OR IGNORE INTO achievements VALUES (?, ?)")
            .bind(id)
            .bind(now)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn limite_diario_nao_perde_os_pontos_para_sempre() {
        let db = Storage::in_memory().await.unwrap();
        let day = 24 * 60 * 60;
        let open = |origin: &str, at| XpEvent {
            kind: "open".into(),
            origin: origin.into(),
            points: 50,
            at,
        };
        assert_eq!(db.xp_record(&open("a", 0), 2).await.unwrap(), 50);
        assert_eq!(db.xp_record(&open("a", 1), 2).await.unwrap(), 0);
        assert_eq!(db.xp_record(&open("b", 1), 2).await.unwrap(), 50);
        assert_eq!(db.xp_record(&open("c", 1), 2).await.unwrap(), 0);
        assert_eq!(db.xp_count("open").await.unwrap(), 3);
        // Em outro dia, o que ficou de fora vale; o que já pontuou, não.
        assert_eq!(db.xp_record(&open("c", 2 * day), 2).await.unwrap(), 50);
        assert_eq!(db.xp_record(&open("a", 2 * day), 2).await.unwrap(), 0);
        assert_eq!(db.xp_total().await.unwrap(), 150);
        assert_eq!(db.xp_recent(1).await.unwrap()[0].origin, "c");
    }

    #[tokio::test]
    async fn conquista_desbloqueia_uma_vez() {
        let db = Storage::in_memory().await.unwrap();
        assert!(db.achievement_unlock("x", 1).await.unwrap());
        assert!(!db.achievement_unlock("x", 2).await.unwrap());
        assert_eq!(db.achievements().await.unwrap(), [("x".to_owned(), 1)]);
    }
}

//! Novidades: versões publicadas pelos projetos clonados e favoritos.

use serde::Serialize;
use tensora_github::{ApiError, Fetched};

use crate::{AppError, Launcher, PAGE_FRESH_SECONDS, RepoApi};

/// "Verificar agora" ainda respeita um intervalo mínimo.
const FORCED_FRESH_SECONDS: i64 = 5 * 60;
/// Sem conta, o GitHub aceita 60 consultas por hora para o app inteiro.
const LIMIT_ANONYMOUS: u32 = 20;
const LIMIT_SIGNED_IN: u32 = 100;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseView {
    pub full_name: String,
    pub tag: String,
    pub title: Option<String>,
    pub url: String,
    /// HTML de terceiros; a interface sanitiza.
    pub notes: String,
    pub published_at: Option<String>,
    pub seen: bool,
}

#[derive(Debug, Serialize)]
pub struct ReleaseFeed {
    pub releases: Vec<ReleaseView>,
    /// O que interrompeu a consulta. A lista guardada continua valendo.
    pub failure: Option<AppError>,
}

impl<A> Launcher<A> {
    pub async fn releases(&self) -> Result<ReleaseFeed, AppError> {
        let rows = self.storage.releases().await?.into_iter();
        let releases = rows.map(|r| ReleaseView {
            full_name: r.full_name,
            tag: r.tag,
            title: r.title,
            url: r.url,
            notes: r.notes,
            published_at: r.published_at,
            seen: r.seen,
        });
        Ok(ReleaseFeed {
            releases: releases.collect(),
            failure: None,
        })
    }

    pub async fn mark_releases_seen(&self) -> Result<(), AppError> {
        Ok(self.storage.releases_seen().await?)
    }
}

impl<A: RepoApi> Launcher<A> {
    pub async fn check_releases(&self, force: bool, now: i64) -> Result<ReleaseFeed, AppError> {
        let fresh = match force {
            true => FORCED_FRESH_SECONDS,
            false => PAGE_FRESH_SECONDS,
        };
        let limit = match self.api.signed_in() {
            true => LIMIT_SIGNED_IN,
            false => LIMIT_ANONYMOUS,
        };
        let mut failure = None;
        for (name, etag) in self.storage.releases_due(now - fresh, limit).await? {
            match self.api.latest_release(&name, etag.as_deref()).await {
                Ok(Fetched::Modified {
                    value: Some(release),
                    etag,
                }) => {
                    let etag = etag.as_deref();
                    self.storage.release_put(&name, &release, etag, now).await?;
                }
                Err(error @ (ApiError::Offline | ApiError::RateLimited { .. })) => {
                    failure = Some(error.into());
                    break;
                }
                // Sem versão publicada, sem mudança, ou um projeto com problema: segue para o próximo.
                Ok(_) | Err(_) => self.storage.release_checked(&name, now).await?,
            }
        }
        Ok(ReleaseFeed {
            failure,
            ..self.releases().await?
        })
    }
}

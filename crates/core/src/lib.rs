//! Casos de uso do launcher.

mod account;
mod assistant;
mod chats;
mod editors;
mod error;
mod extensions;
mod favorites;
mod library;
mod news;
mod plugins;
mod progress;
mod reading;
mod releases;

use std::future::Future;

use account::PendingLogin;
pub use account::{AccountView, LoginCode};
use assistant::ActiveQuestion;
pub use assistant::{Answer, AssistantSearch, Turn};
pub use chats::{ChatTurn, ChatView};
pub use editors::Editor;
pub use error::AppError;
use extensions::PendingPlan;
pub use extensions::{Extension, ExtensionState, Paths, PlanView, SkillSource};
pub use favorites::{Collection, Favorite, FavoritesView};
use library::ActiveClones;
pub use library::{CloneRequest, EditorChoice, LibraryItem};
pub use news::Edition;
pub use plugins::{InstalledPluginView, PluginState};
pub use progress::{ProgressView, Reward};
pub use reading::Explanation;
pub use releases::{ReleaseFeed, ReleaseView};
use serde::{Serialize, de::DeserializeOwned};
use tensora_domain::{
    ExtensionHint, ReleaseNotes, RepoDetails, SearchParams, SearchResults, split_full_name,
};
use tensora_github::{ApiError, Fetched, GithubClient};
use tensora_storage::{CacheEntry, Storage};

const FRESH_SECONDS: i64 = 10 * 60;
/// A página do repositório gasta 5 das 60 chamadas por hora do GitHub, e muda pouco.
const PAGE_FRESH_SECONDS: i64 = 6 * 60 * 60;
const KEEP_SECONDS: i64 = 30 * 24 * 60 * 60;

pub trait RepoApi: Send + Sync {
    fn search(
        &self,
        params: &SearchParams,
        etag: Option<&str>,
    ) -> impl Future<Output = Result<Fetched<SearchResults>, ApiError>> + Send;

    fn readme(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> impl Future<Output = Result<Fetched<Option<String>>, ApiError>> + Send;

    fn extension_hint(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> impl Future<Output = Result<Fetched<Option<ExtensionHint>>, ApiError>> + Send;

    fn details(
        &self,
        full_name: &str,
    ) -> impl Future<Output = Result<Fetched<RepoDetails>, ApiError>> + Send;

    fn latest_release(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> impl Future<Output = Result<Fetched<Option<ReleaseNotes>>, ApiError>> + Send;

    /// Um arquivo da pasta pública de notícias.
    fn news(
        &self,
        file: &str,
        etag: Option<&str>,
    ) -> impl Future<Output = Result<Fetched<String>, ApiError>> + Send;

    /// Com conta, o limite de consultas é maior.
    fn signed_in(&self) -> bool;
}

impl RepoApi for GithubClient {
    async fn news(&self, file: &str, etag: Option<&str>) -> Result<Fetched<String>, ApiError> {
        GithubClient::news(self, file, etag).await
    }

    async fn latest_release(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> Result<Fetched<Option<ReleaseNotes>>, ApiError> {
        GithubClient::latest_release(self, full_name, etag).await
    }

    fn signed_in(&self) -> bool {
        GithubClient::signed_in(self)
    }

    async fn details(&self, full_name: &str) -> Result<Fetched<RepoDetails>, ApiError> {
        GithubClient::details(self, full_name).await
    }

    async fn search(
        &self,
        params: &SearchParams,
        etag: Option<&str>,
    ) -> Result<Fetched<SearchResults>, ApiError> {
        GithubClient::search(self, params, etag).await
    }

    async fn readme(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> Result<Fetched<Option<String>>, ApiError> {
        GithubClient::readme(self, full_name, etag).await
    }

    async fn extension_hint(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> Result<Fetched<Option<ExtensionHint>>, ApiError> {
        GithubClient::extension_hint(self, full_name, etag).await
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchOutcome {
    #[serde(flatten)]
    pub results: SearchResults,
    pub page: u32,
    pub fetched_at: i64,
    /// Presente quando o GitHub falhou e os dados são de uma busca antiga.
    pub stale_because: Option<AppError>,
}

struct Cached<T> {
    value: T,
    fetched_at: i64,
    stale_because: Option<AppError>,
}

pub struct Launcher<A> {
    api: A,
    storage: Storage,
    active: ActiveClones,
    paths: Paths,
    pending: PendingPlan,
    login: PendingLogin,
    question: ActiveQuestion,
    reading: ActiveQuestion,
}

impl<A> Launcher<A> {
    pub fn new(api: A, storage: Storage, paths: Paths) -> Self {
        Self {
            api,
            storage,
            active: ActiveClones::default(),
            paths,
            pending: PendingPlan::default(),
            login: PendingLogin::default(),
            question: ActiveQuestion::default(),
            reading: ActiveQuestion::default(),
        }
    }

    pub async fn clean_cache(&self, now: i64) -> Result<(), AppError> {
        Ok(self.storage.cache_delete_before(now - KEEP_SECONDS).await?)
    }

    /// Usa o cache recente; depois revalida com ETag; se o GitHub falhar, usa o cache antigo.
    async fn cached<T, F>(
        &self,
        key: &str,
        fresh: i64,
        now: i64,
        fetch: impl FnOnce(Option<String>) -> F,
    ) -> Result<Cached<T>, AppError>
    where
        T: Serialize + DeserializeOwned,
        F: Future<Output = Result<Fetched<T>, ApiError>>,
    {
        // Cache é otimização: se falhar ou estiver ilegível, seguimos sem ele.
        let cached = self
            .storage
            .cache_get(key)
            .await
            .ok()
            .flatten()
            .and_then(|entry| {
                let value: T = serde_json::from_str(&entry.body).ok()?;
                Some((entry, value))
            });
        let is_fresh = |entry: &CacheEntry| (0..fresh).contains(&(now - entry.fetched_at));
        let cached = match cached {
            Some((entry, value)) if is_fresh(&entry) => {
                return Ok(Cached {
                    value,
                    fetched_at: entry.fetched_at,
                    stale_because: None,
                });
            }
            other => other,
        };

        let etag = cached.as_ref().and_then(|(entry, _)| entry.etag.clone());
        let (value, etag) = match (fetch(etag).await, cached) {
            (Ok(Fetched::Modified { value, etag }), _) => (value, etag),
            (Ok(Fetched::NotModified), Some((entry, value))) => (value, entry.etag),
            (Ok(Fetched::NotModified), None) => return Err(AppError::unexpected("304 sem cache")),
            (Err(error), Some((entry, value))) => {
                let stale_because = Some(error.into());
                return Ok(Cached {
                    value,
                    fetched_at: entry.fetched_at,
                    stale_because,
                });
            }
            (Err(error), None) => return Err(error.into()),
        };
        if let Ok(body) = serde_json::to_string(&value) {
            let _ = self
                .storage
                .cache_put(
                    key,
                    &CacheEntry {
                        body,
                        etag,
                        fetched_at: now,
                    },
                )
                .await;
        }
        Ok(Cached {
            value,
            fetched_at: now,
            stale_because: None,
        })
    }
}

impl<A: RepoApi> Launcher<A> {
    pub async fn search(&self, params: &SearchParams, now: i64) -> Result<SearchOutcome, AppError> {
        let page = params.page();
        let key = format!(
            "search:{page}:{}:{}",
            params.sort_by_stars(),
            params.query()
        );
        let cached = self
            .cached(&key, FRESH_SECONDS, now, |etag| async move {
                self.api.search(params, etag.as_deref()).await
            })
            .await?;
        Ok(SearchOutcome {
            results: cached.value,
            page,
            fetched_at: cached.fetched_at,
            stale_because: cached.stale_because,
        })
    }

    pub async fn readme(&self, full_name: &str, now: i64) -> Result<Option<String>, AppError> {
        split_full_name(full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        let key = format!("readme:{full_name}");
        let cached = self
            .cached(&key, PAGE_FRESH_SECONDS, now, |etag| async move {
                self.api.readme(full_name, etag.as_deref()).await
            })
            .await?;
        Ok(cached.value)
    }
}

impl<A: RepoApi> Launcher<A> {
    pub async fn details(&self, full_name: &str, now: i64) -> Result<RepoDetails, AppError> {
        split_full_name(full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        let key = format!("details:{full_name}");
        let cached = self
            .cached(&key, PAGE_FRESH_SECONDS, now, |_| {
                self.api.details(full_name)
            })
            .await?;
        Ok(cached.value)
    }

    /// `None` quando não dá para saber sem baixar o repositório.
    pub async fn extension_hint(
        &self,
        full_name: &str,
        now: i64,
    ) -> Result<Option<ExtensionHint>, AppError> {
        split_full_name(full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        let key = format!("extensions:{full_name}");
        let cached = self
            .cached(&key, PAGE_FRESH_SECONDS, now, |etag| async move {
                self.api.extension_hint(full_name, etag.as_deref()).await
            })
            .await?;
        Ok(cached.value)
    }
}

#[cfg(test)]
mod tests {
    use std::{path::Path, sync::Mutex};

    use tensora_agents::AgentHome;

    use super::*;

    /// Responde com a fila de respostas e guarda os ETags recebidos.
    struct FakeApi {
        replies: Mutex<Vec<Result<Fetched<SearchResults>, ApiError>>>,
        etags: Mutex<Vec<Option<String>>>,
    }

    impl RepoApi for FakeApi {
        /// Uma edição por dia; a de "2026-12-22-1" vem quebrada. Depois da primeira leitura
        /// do índice, o servidor cai.
        async fn news(&self, file: &str, _: Option<&str>) -> Result<Fetched<String>, ApiError> {
            let mut etags = self.etags.lock().unwrap();
            let first = !etags.iter().any(|e| e.as_deref() == Some("index.json"));
            etags.push(Some(file.to_owned()));
            let value = match file {
                "index.json" if !first => return Err(ApiError::Offline),
                "index.json" => {
                    r#"{"editions":["2026-12-22-1","2026-12-23-2","2026-12-24-1"]}"#.into()
                }
                "editions/2026-12-22-1.json" => "{}".into(),
                _ => crate::news::tests::edition(&file[9..19], &["a"]),
            };
            Ok(Fetched::Modified {
                value,
                etag: Some("e1".into()),
            })
        }

        /// "limite/x" simula o limite do GitHub; "vazio/x" não publica versões.
        async fn latest_release(
            &self,
            full_name: &str,
            etag: Option<&str>,
        ) -> Result<Fetched<Option<ReleaseNotes>>, ApiError> {
            self.etags.lock().unwrap().push(etag.map(str::to_owned));
            if full_name.starts_with("limite") {
                return Err(ApiError::RateLimited { reset_at: None });
            }
            let value = (!full_name.starts_with("vazio")).then(|| ReleaseNotes {
                tag: "v1".into(),
                title: None,
                url: String::new(),
                notes: String::new(),
                published_at: None,
            });
            Ok(Fetched::Modified {
                value,
                etag: Some("e1".into()),
            })
        }

        fn signed_in(&self) -> bool {
            false
        }

        async fn details(&self, _: &str) -> Result<Fetched<RepoDetails>, ApiError> {
            unreachable!()
        }

        async fn search(
            &self,
            _: &SearchParams,
            etag: Option<&str>,
        ) -> Result<Fetched<SearchResults>, ApiError> {
            self.etags.lock().unwrap().push(etag.map(str::to_owned));
            self.replies.lock().unwrap().remove(0)
        }

        async fn readme(
            &self,
            _: &str,
            _: Option<&str>,
        ) -> Result<Fetched<Option<String>>, ApiError> {
            unreachable!()
        }

        async fn extension_hint(
            &self,
            _: &str,
            _: Option<&str>,
        ) -> Result<Fetched<Option<ExtensionHint>>, ApiError> {
            unreachable!()
        }
    }

    fn paths(root: &Path) -> Paths {
        Paths {
            sources: root.join("sources"),
            agents: AgentHome::new(root.join("home")),
            secrets: "tensora-test".into(),
        }
    }

    /// Launcher sem GitHub, com todas as pastas dentro de `root`.
    pub(crate) async fn launcher_in(root: &Path) -> Launcher<()> {
        Launcher::new((), Storage::in_memory().await.unwrap(), paths(root))
    }

    async fn launcher(replies: Vec<Result<Fetched<SearchResults>, ApiError>>) -> Launcher<FakeApi> {
        let api = FakeApi {
            replies: Mutex::new(replies),
            etags: Mutex::default(),
        };
        Launcher::new(
            api,
            Storage::in_memory().await.unwrap(),
            paths(Path::new("")),
        )
    }

    fn found(total: u64) -> Result<Fetched<SearchResults>, ApiError> {
        let value = SearchResults {
            total,
            repos: vec![],
        };
        Ok(Fetched::Modified {
            value,
            etag: Some("v1".into()),
        })
    }

    #[tokio::test]
    async fn edicoes_ficam_guardadas_quando_a_internet_cai() {
        let app = launcher(vec![]).await;
        let dates = async |refresh, now| -> Vec<String> {
            let editions = app.editions(refresh, now).await;
            editions.into_iter().map(|e| e.to).collect()
        };
        let calls = || app.api.etags.lock().unwrap().len();
        assert!(dates(false, 0).await.is_empty());
        assert_eq!(calls(), 0);

        // A edição quebrada fica de fora; as outras vêm da mais nova para a mais antiga.
        assert_eq!(dates(true, 0).await, ["2026-12-24", "2026-12-23"]);
        assert_eq!(calls(), 4);
        assert_eq!(dates(false, 1).await.len(), 2);
        assert_eq!(calls(), 4);
        // Sem internet, só o índice e a que faltava são pedidos de novo.
        assert_eq!(dates(true, FRESH_SECONDS).await.len(), 2);
        assert_eq!(calls(), 6);
    }

    #[tokio::test]
    async fn novidades_respeitam_intervalo_e_param_no_limite() {
        let app = launcher(vec![]).await;
        let watch = async |name: &str, at| {
            app.storage.favorite_put(name, "{}", at).await.unwrap();
        };
        watch("a/b", 1).await;
        watch("vazio/c", 2).await;
        let now = 1_000_000;
        let feed = app.check_releases(false, now).await.unwrap();
        assert_eq!((feed.releases.len(), feed.failure), (1, None));
        app.check_releases(false, now + 60).await.unwrap();
        assert_eq!(app.api.etags.lock().unwrap().len(), 2);

        watch("limite/d", 3).await;
        let feed = app.check_releases(true, now + 600).await.unwrap();
        assert_eq!(feed.failure, Some(AppError::RateLimited { reset_at: None }));
        // O projeto nunca consultado vem primeiro e interrompe a rodada; a lista guardada continua.
        assert_eq!(feed.releases.len(), 1);
        assert_eq!(app.api.etags.lock().unwrap().len(), 3);
    }

    #[tokio::test]
    async fn cache_recente_evita_nova_chamada() {
        let app = launcher(vec![found(5)]).await;
        let params = SearchParams::default();
        app.search(&params, 0).await.unwrap();
        let second = app.search(&params, FRESH_SECONDS - 1).await.unwrap();
        assert_eq!(second.results.total, 5);
        assert_eq!(app.api.etags.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn cache_vencido_revalida_com_etag() {
        let app = launcher(vec![found(5), Ok(Fetched::NotModified)]).await;
        let params = SearchParams::default();
        app.search(&params, 0).await.unwrap();
        let second = app.search(&params, FRESH_SECONDS).await.unwrap();
        assert_eq!(
            (second.results.total, second.fetched_at),
            (5, FRESH_SECONDS)
        );
        assert_eq!(
            *app.api.etags.lock().unwrap(),
            [None, Some("v1".to_owned())]
        );
    }

    #[tokio::test]
    async fn falha_usa_cache_antigo_e_avisa() {
        let app = launcher(vec![found(5), Err(ApiError::Offline)]).await;
        let params = SearchParams::default();
        app.search(&params, 0).await.unwrap();
        let second = app.search(&params, FRESH_SECONDS).await.unwrap();
        assert_eq!(second.results.total, 5);
        assert_eq!(second.stale_because, Some(AppError::Offline));
    }

    #[tokio::test]
    async fn limite_sem_cache_vira_erro() {
        let app = launcher(vec![Err(ApiError::RateLimited { reset_at: Some(9) })]).await;
        let error = app.search(&SearchParams::default(), 0).await.unwrap_err();
        assert_eq!(
            serde_json::to_string(&error).unwrap(),
            r#"{"kind":"rateLimited","resetAt":9}"#
        );
    }
}

//! Cliente da API pública do GitHub.

mod login;

use std::{collections::BTreeMap, sync::RwLock, time::Duration};

pub use login::{DeviceCode, LoginPoll};
use reqwest::{StatusCode, header};
use serde::{Deserialize, de::DeserializeOwned};
use tensora_domain::{
    Contributor, ExtensionHint, LanguageUse, PER_PAGE, Release, Repo, RepoDetails, SearchParams,
    SearchResults,
};

const CONTRIBUTORS: usize = 8;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("limite da API atingido")]
    RateLimited { reset_at: Option<i64> },
    #[error("sem conexão com o GitHub")]
    Offline,
    #[error("busca inválida")]
    InvalidQuery,
    #[error("autorização recusada")]
    Unauthorized,
    #[error("resposta inesperada: {0}")]
    Unexpected(String),
}

#[derive(Debug)]
pub enum Fetched<T> {
    Modified { value: T, etag: Option<String> },
    NotModified,
}

pub struct Config {
    /// Identifica o cadastro do app no GitHub. É público; vazio desliga o login.
    pub client_id: String,
    pub api: String,
    pub web: String,
}

impl Config {
    pub fn new(client_id: &str) -> Self {
        Self {
            client_id: client_id.to_owned(),
            api: "https://api.github.com".into(),
            web: "https://github.com".into(),
        }
    }
}

enum Auth {
    None,
    Token(String),
    /// O GitHub recusou a autorização que tínhamos.
    Rejected,
}

pub struct GithubClient {
    http: reqwest::Client,
    config: Config,
    auth: RwLock<Auth>,
}

impl GithubClient {
    pub fn new(config: Config) -> Result<Self, ApiError> {
        let http = reqwest::Client::builder()
            .user_agent("tensora")
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| ApiError::Unexpected(e.to_string()))?;
        Ok(Self {
            http,
            config,
            auth: RwLock::new(Auth::None),
        })
    }

    pub fn set_token(&self, token: Option<String>) {
        *self.auth.write().unwrap() = token.map_or(Auth::None, Auth::Token);
    }

    pub fn signed_in(&self) -> bool {
        matches!(*self.auth.read().unwrap(), Auth::Token(_))
    }

    pub fn token_rejected(&self) -> bool {
        matches!(*self.auth.read().unwrap(), Auth::Rejected)
    }

    /// Usa a conta, se houver. Se o GitHub a recusar, repete sem conta.
    async fn send(
        &self,
        request: reqwest::RequestBuilder,
        etag: Option<&str>,
    ) -> Result<Option<(reqwest::Response, Option<String>)>, ApiError> {
        let token = match &*self.auth.read().unwrap() {
            Auth::Token(token) => Some(token.clone()),
            _ => None,
        };
        if let (Some(token), Some(request)) = (token, request.try_clone()) {
            match send(request.bearer_auth(&token), etag).await {
                Err(ApiError::Unauthorized) => {
                    let mut auth = self.auth.write().unwrap();
                    // Pode já haver um login mais novo.
                    if matches!(&*auth, Auth::Token(current) if *current == token) {
                        *auth = Auth::Rejected;
                    }
                }
                other => return other,
            }
        }
        send(request, etag).await
    }

    pub async fn search(
        &self,
        params: &SearchParams,
        etag: Option<&str>,
    ) -> Result<Fetched<SearchResults>, ApiError> {
        let mut request = self
            .http
            .get(format!("{}/search/repositories", self.config.api))
            .header(header::ACCEPT, "application/vnd.github+json")
            .query(&[("q", params.query())])
            .query(&[("per_page", PER_PAGE), ("page", params.page())]);
        if params.sort_by_stars() {
            request = request.query(&[("sort", "stars")]);
        }
        let Some((response, etag)) = self.send(request, etag).await? else {
            return Ok(Fetched::NotModified);
        };
        if response.status() == StatusCode::NOT_FOUND {
            return Err(ApiError::Unexpected("404".into()));
        }
        let body: ApiSearch = response
            .json()
            .await
            .map_err(|e| ApiError::Unexpected(e.to_string()))?;
        Ok(Fetched::Modified {
            value: body.into(),
            etag,
        })
    }

    /// Skills e plugins que o repositório parece ter, sem baixá-lo.
    pub async fn extension_hint(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> Result<Fetched<Option<ExtensionHint>>, ApiError> {
        let request = self
            .http
            .get(format!(
                "{}/repos/{full_name}/git/trees/HEAD",
                self.config.api
            ))
            .query(&[("recursive", "1")])
            .header(header::ACCEPT, "application/vnd.github+json");
        let Some((response, etag)) = self.send(request, etag).await? else {
            return Ok(Fetched::NotModified);
        };
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(Fetched::Modified {
                value: Some(ExtensionHint {
                    skills: 0,
                    plugins: false,
                }),
                etag: None,
            });
        }
        let tree: ApiTree = response
            .json()
            .await
            .map_err(|e| ApiError::Unexpected(e.to_string()))?;
        Ok(Fetched::Modified {
            value: hint(&tree),
            etag,
        })
    }

    /// Linguagens, contribuidores e última versão: três chamadas ao mesmo tempo.
    pub async fn details(&self, full_name: &str) -> Result<Fetched<RepoDetails>, ApiError> {
        let (languages, contributors, release) = tokio::join!(
            self.part(full_name, "languages"),
            self.part(full_name, "contributors"),
            self.part(full_name, "releases/latest"),
        );
        Ok(Fetched::Modified {
            value: details(languages?, contributors?, release?),
            etag: None,
        })
    }

    /// `None` quando não existe ou o GitHub se recusa a calcular (repositórios enormes).
    async fn part<T: DeserializeOwned>(
        &self,
        full_name: &str,
        part: &str,
    ) -> Result<Option<T>, ApiError> {
        let request = self
            .http
            .get(format!("{}/repos/{full_name}/{part}", self.config.api))
            .header(header::ACCEPT, "application/vnd.github+json");
        match self.send(request, None).await {
            Ok(Some((response, _))) if response.status() == StatusCode::OK => {
                Ok(response.json().await.ok())
            }
            Ok(_) | Err(ApiError::Unexpected(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// README já convertido em HTML pelo GitHub, ou `None` se não houver.
    pub async fn readme(
        &self,
        full_name: &str,
        etag: Option<&str>,
    ) -> Result<Fetched<Option<String>>, ApiError> {
        let request = self
            .http
            .get(format!("{}/repos/{full_name}/readme", self.config.api))
            .header(header::ACCEPT, "application/vnd.github.html+json");
        let Some((response, etag)) = self.send(request, etag).await? else {
            return Ok(Fetched::NotModified);
        };
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(Fetched::Modified {
                value: None,
                etag: None,
            });
        }
        let html = response.text().await.map_err(|_| ApiError::Offline)?;
        Ok(Fetched::Modified {
            value: Some(html),
            etag,
        })
    }
}

fn details(
    languages: Option<BTreeMap<String, u64>>,
    contributors: Option<Vec<ApiContributor>>,
    release: Option<ApiRelease>,
) -> RepoDetails {
    let mut languages: Vec<_> = languages
        .unwrap_or_default()
        .into_iter()
        .map(|(name, bytes)| LanguageUse { name, bytes })
        .collect();
    languages.sort_by_key(|l| std::cmp::Reverse(l.bytes));
    RepoDetails {
        languages,
        contributors: contributors
            .unwrap_or_default()
            .into_iter()
            .filter(|c| c.kind != "Bot")
            .take(CONTRIBUTORS)
            .map(|c| Contributor {
                login: c.login,
                avatar_url: c.avatar_url,
                url: c.html_url,
                contributions: c.contributions,
            })
            .collect(),
        release: release.map(|r| Release {
            tag: r.tag_name,
            url: r.html_url,
            published_at: r.published_at,
        }),
    }
}

/// O site é texto livre do dono do repositório.
fn web_url(url: Option<String>) -> Option<String> {
    url.filter(|u| u.starts_with("https://") || u.starts_with("http://"))
}

#[derive(Deserialize)]
struct ApiContributor {
    login: String,
    avatar_url: String,
    html_url: String,
    contributions: u64,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    published_at: Option<String>,
}

/// `None` quando o repositório é grande demais para o GitHub listar por inteiro.
fn hint(tree: &ApiTree) -> Option<ExtensionHint> {
    let is_skill = |e: &&ApiEntry| e.path == "SKILL.md" || e.path.ends_with("/SKILL.md");
    let skills = tree.tree.iter().filter(is_skill).count() as u32;
    let plugins = tree
        .tree
        .iter()
        .any(|e| e.path == ".claude-plugin/marketplace.json");
    (!tree.truncated).then_some(ExtensionHint { skills, plugins })
}

#[derive(Deserialize)]
struct ApiTree {
    tree: Vec<ApiEntry>,
    #[serde(default)]
    truncated: bool,
}

#[derive(Deserialize)]
struct ApiEntry {
    path: String,
}

/// Envia e trata os erros comuns. `None` significa "não mudou"; o 404 fica com quem chamou.
async fn send(
    request: reqwest::RequestBuilder,
    etag: Option<&str>,
) -> Result<Option<(reqwest::Response, Option<String>)>, ApiError> {
    let mut request = request.header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(etag) = etag {
        request = request.header(header::IF_NONE_MATCH, etag);
    }
    let response = request.send().await.map_err(|_| ApiError::Offline)?;
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    };
    let etag = header("etag");
    let limited = is_rate_limit(
        response.status(),
        header("x-ratelimit-remaining").as_deref(),
        header("retry-after").as_deref(),
    );
    match response.status() {
        StatusCode::OK | StatusCode::NOT_FOUND => Ok(Some((response, etag))),
        StatusCode::NOT_MODIFIED => Ok(None),
        StatusCode::UNAUTHORIZED => Err(ApiError::Unauthorized),
        StatusCode::UNPROCESSABLE_ENTITY => Err(ApiError::InvalidQuery),
        _ if limited => Err(ApiError::RateLimited {
            reset_at: header("x-ratelimit-reset").and_then(|v| v.parse().ok()),
        }),
        status => Err(ApiError::Unexpected(status.to_string())),
    }
}

fn is_rate_limit(status: StatusCode, remaining: Option<&str>, retry_after: Option<&str>) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS
        || (status == StatusCode::FORBIDDEN && (remaining == Some("0") || retry_after.is_some()))
}

#[derive(Deserialize)]
struct ApiSearch {
    total_count: u64,
    items: Vec<ApiRepo>,
}

#[derive(Deserialize)]
struct ApiRepo {
    id: u64,
    full_name: String,
    description: Option<String>,
    html_url: String,
    owner: ApiOwner,
    language: Option<String>,
    license: Option<ApiLicense>,
    stargazers_count: u64,
    pushed_at: Option<String>,
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    forks_count: u64,
    #[serde(default)]
    open_issues_count: u64,
    homepage: Option<String>,
    created_at: Option<String>,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    archived: bool,
}

#[derive(Deserialize)]
struct ApiOwner {
    avatar_url: String,
}

#[derive(Deserialize)]
struct ApiLicense {
    spdx_id: Option<String>,
}

impl From<ApiSearch> for SearchResults {
    fn from(api: ApiSearch) -> Self {
        Self {
            total: api.total_count,
            repos: api.items.into_iter().map(Repo::from).collect(),
        }
    }
}

impl From<ApiRepo> for Repo {
    fn from(api: ApiRepo) -> Self {
        Self {
            id: api.id,
            full_name: api.full_name,
            description: api.description,
            url: api.html_url,
            avatar_url: api.owner.avatar_url,
            language: api.language,
            license: api
                .license
                .and_then(|l| l.spdx_id)
                .filter(|id| id != "NOASSERTION"),
            stars: api.stargazers_count,
            pushed_at: api.pushed_at,
            topics: api.topics,
            forks: api.forks_count,
            open_issues: api.open_issues_count,
            homepage: web_url(api.homepage),
            created_at: api.created_at,
            size_kb: api.size,
            archived: api.archived,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converte_resposta_com_campos_nulos() {
        let api: ApiSearch = serde_json::from_str(
            r#"{"total_count":1,"incomplete_results":false,"items":[{"id":7,"full_name":"a/b",
            "description":null,"html_url":"https://github.com/a/b","owner":{"avatar_url":"x"},
            "language":null,"license":{"spdx_id":"NOASSERTION"},"stargazers_count":3,"pushed_at":null}]}"#,
        )
        .unwrap();
        let results = SearchResults::from(api);
        assert_eq!(results.total, 1);
        assert_eq!(results.repos[0].license, None);
        assert!(results.repos[0].topics.is_empty());
    }

    #[test]
    fn detalhes_ordenam_linguagens_e_ignoram_robos() {
        let languages = serde_json::from_str(r#"{"C":1,"Rust":9}"#).unwrap();
        let person = |login: &str, kind: &str| {
            format!(
                r#"{{"login":"{login}","avatar_url":"","html_url":"","contributions":1,"type":"{kind}"}}"#
            )
        };
        let people = format!("[{},{}]", person("robo", "Bot"), person("ana", "User"));
        let details = details(languages, serde_json::from_str(&people).unwrap(), None);
        assert_eq!(details.languages[0].name, "Rust");
        assert_eq!(details.contributors.len(), 1);
        assert_eq!(details.contributors[0].login, "ana");
        assert_eq!(web_url(Some("javascript:alert(1)".into())), None);
    }

    #[test]
    fn conta_skills_e_reconhece_lista_cortada() {
        let tree = |cut: bool| -> ApiTree {
            let json = format!(
                r#"{{"truncated":{cut},"tree":[{{"path":".claude-plugin/marketplace.json"}},{{"path":"SKILL.md"}},{{"path":"a/SKILL.md"}},{{"path":"a/NOTSKILL.md"}}]}}"#
            );
            serde_json::from_str(&json).unwrap()
        };
        assert_eq!(
            hint(&tree(false)),
            Some(ExtensionHint {
                skills: 2,
                plugins: true
            })
        );
        assert_eq!(hint(&tree(true)), None);
    }

    #[test]
    fn distingue_limite_de_acesso_negado() {
        assert!(is_rate_limit(StatusCode::FORBIDDEN, Some("0"), None));
        assert!(is_rate_limit(StatusCode::FORBIDDEN, Some("5"), Some("60")));
        assert!(is_rate_limit(StatusCode::TOO_MANY_REQUESTS, None, None));
        assert!(!is_rate_limit(StatusCode::FORBIDDEN, Some("5"), None));
    }
}

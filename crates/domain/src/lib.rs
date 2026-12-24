//! Tipos e regras puras. Não acessa rede, disco ou banco.

mod progress;

pub use progress::*;
use serde::{Deserialize, Serialize};

pub const PER_PAGE: u32 = 30;
/// A busca do GitHub só entrega os primeiros 1.000 resultados.
pub const MAX_PAGE: u32 = 1000_u32.div_ceil(PER_PAGE);
const DEFAULT_MIN_STARS: u32 = 1000;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SearchParams {
    pub text: String,
    pub language: String,
    pub topic: String,
    pub min_stars: u32,
    /// Data AAAA-MM-DD; vazia não filtra.
    pub created_after: String,
    pub page: u32,
}

impl SearchParams {
    pub fn page(&self) -> u32 {
        self.page.clamp(1, MAX_PAGE)
    }

    /// Monta a consulta na sintaxe de busca do GitHub.
    pub fn query(&self) -> String {
        let mut parts = Vec::new();
        let text = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !text.is_empty() {
            parts.push(text);
        }
        for (name, value) in [("language", &self.language), ("topic", &self.topic)] {
            let value = value.replace('"', "");
            let value = value.trim();
            if !value.is_empty() {
                parts.push(format!("{name}:\"{value}\""));
            }
        }
        if self.min_stars > 0 {
            parts.push(format!("stars:>={}", self.min_stars));
        }
        let is_date = |c: char| c.is_ascii_digit() || c == '-';
        if !self.created_after.is_empty() && self.created_after.chars().all(is_date) {
            parts.push(format!("created:>={}", self.created_after));
        }
        // O GitHub recusa busca vazia; sem filtros, mostramos os populares.
        if parts.is_empty() {
            parts.push(format!("stars:>={DEFAULT_MIN_STARS}"));
        }
        parts.join(" ")
    }

    /// Sem texto não há relevância a calcular, então ordenamos por estrelas.
    pub fn sort_by_stars(&self) -> bool {
        self.text.trim().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repo {
    pub id: u64,
    pub full_name: String,
    pub description: Option<String>,
    pub url: String,
    pub avatar_url: String,
    pub language: Option<String>,
    pub license: Option<String>,
    pub stars: u64,
    pub pushed_at: Option<String>,
    pub topics: Vec<String>,
    pub forks: u64,
    /// Issues e pull requests: o GitHub soma os dois.
    pub open_issues: u64,
    pub homepage: Option<String>,
    pub created_at: Option<String>,
    pub size_kb: u64,
    pub archived: bool,
}

/// Dados extras da página do repositório. O que o GitHub não informa fica vazio.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoDetails {
    /// Da mais usada para a menos usada.
    pub languages: Vec<LanguageUse>,
    pub contributors: Vec<Contributor>,
    pub release: Option<Release>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LanguageUse {
    pub name: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contributor {
    pub login: String,
    pub avatar_url: String,
    pub url: String,
    pub contributions: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub tag: String,
    pub url: String,
    pub published_at: Option<String>,
}

/// Última versão publicada, com o texto dela em HTML.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseNotes {
    pub tag: String,
    pub title: Option<String>,
    pub url: String,
    pub notes: String,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub total: u64,
    pub repos: Vec<Repo>,
}

/// Conta do GitHub conectada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub login: String,
    pub name: Option<String>,
    pub avatar_url: String,
}

/// Dados públicos da conta conectada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub url: String,
    pub bio: Option<String>,
    pub company: Option<String>,
    pub location: Option<String>,
    pub website: Option<String>,
    pub followers: u64,
    pub following: u64,
    pub public_repos: u64,
    pub created_at: Option<String>,
    /// Os que receberam commits por último.
    pub repos: Vec<Repo>,
    /// Os últimos que ganharam estrela.
    pub starred: Vec<Repo>,
}

/// Projeto clonado pelo launcher.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub full_name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub path: String,
    pub cloned_at: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "phase", rename_all = "camelCase")]
pub enum CloneProgress {
    Connecting,
    Receiving {
        done: usize,
        total: usize,
        bytes: usize,
    },
    Writing {
        done: usize,
        total: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateStatus {
    UpToDate,
    Available,
    /// Sem ramo remoto para comparar.
    Unknown,
}

/// O que dá para saber sobre extensões de um repositório sem baixá-lo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionHint {
    pub skills: u32,
    /// Tem um catálogo de plugins do Claude Code.
    pub plugins: bool,
}

/// Separa `dono/nome`, recusando qualquer coisa que possa virar outro caminho ou URL.
pub fn split_full_name(full_name: &str) -> Option<(&str, &str)> {
    let valid = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    full_name
        .split_once('/')
        .filter(|(owner, name)| valid(owner) && valid(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combina_texto_e_filtros() {
        let params = SearchParams {
            text: "  game   engine ".into(),
            language: "Jupyter Notebook".into(),
            topic: "ai".into(),
            min_stars: 100,
            created_after: "2026-01-31".into(),
            page: 1,
        };
        assert_eq!(
            params.query(),
            r#"game engine language:"Jupyter Notebook" topic:"ai" stars:>=100 created:>=2026-01-31"#
        );
        assert!(!params.sort_by_stars());
    }

    #[test]
    fn busca_vazia_mostra_populares() {
        let params = SearchParams::default();
        assert_eq!(params.query(), "stars:>=1000");
        assert!(params.sort_by_stars());
    }

    #[test]
    fn filtro_nao_escapa_das_aspas() {
        let params = SearchParams {
            language: "\"rust\" user:x".into(),
            ..Default::default()
        };
        assert_eq!(params.query(), r#"language:"rust user:x""#);
    }

    #[test]
    fn data_invalida_nao_entra_na_busca() {
        let params = SearchParams {
            min_stars: 10,
            created_after: "2026 user:x".into(),
            ..Default::default()
        };
        assert_eq!(params.query(), "stars:>=10");
    }

    #[test]
    fn pagina_fica_no_intervalo_aceito() {
        assert_eq!(SearchParams::default().page(), 1);
        assert_eq!(
            SearchParams {
                page: 999,
                ..Default::default()
            }
            .page(),
            34
        );
    }

    #[test]
    fn nome_do_repositorio_nao_vira_caminho() {
        assert_eq!(split_full_name("a-b/c.d"), Some(("a-b", "c.d")));
        for bad in [
            "a", "a/", "a/..", "../b", "a/b/c", "a/b\\c", "a/b c", "a/b:c",
        ] {
            assert_eq!(split_full_name(bad), None, "{bad}");
        }
    }
}

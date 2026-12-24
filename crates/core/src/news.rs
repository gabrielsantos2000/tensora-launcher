//! Edições de notícias publicadas fora do app: um índice e um arquivo por edição.

use serde::{Deserialize, Serialize};
use tensora_domain::split_full_name;
use tensora_github::{ApiError, Fetched};

use crate::{FRESH_SECONDS, Launcher, RepoApi};

/// Edições guardadas e exibidas, da mais nova para a mais antiga.
const KEEP: usize = 14;
const MAX_ART: usize = 200_000;

/// Os nomes têm a data e a revisão, como `2026-12-24-1`. Um arquivo publicado nunca muda:
/// uma correção sai com outro nome.
#[derive(Serialize, Deserialize)]
struct Index {
    editions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text<T> {
    #[serde(rename = "pt-BR")]
    pt: T,
    en: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Topic {
    Models,
    Tools,
    OpenSource,
    Security,
    Society,
    Brazil,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Source {
    name: String,
    url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewsItem {
    pub id: String,
    topic: Topic,
    #[serde(default)]
    highlight: bool,
    source: String,
    url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repo: Option<String>,
    title: Text<String>,
    summary: Text<String>,
    body: Text<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sources: Option<Vec<Source>>,
    /// Ilustração em SVG.
    art: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edition {
    from: String,
    pub to: String,
    title: Text<String>,
    intro: Text<String>,
    pub items: Vec<NewsItem>,
}

/// Uma notícia que esta versão do app não entende fica de fora, sem perder as outras.
#[derive(Deserialize)]
struct RawEdition {
    from: String,
    to: String,
    title: Text<String>,
    intro: Text<String>,
    items: Vec<serde_json::Value>,
}

fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts[..] else {
        return false;
    };
    let number = |part: &str, len: usize| match part.len() == len {
        true if part.bytes().all(|b| b.is_ascii_digit()) => part.parse::<u32>().ok(),
        _ => None,
    };
    number(year, 4).is_some()
        && number(month, 2).is_some_and(|m| (1..=12).contains(&m))
        && number(day, 2).is_some_and(|d| (1..=31).contains(&d))
}

fn is_name(name: &str) -> bool {
    name.rsplit_once('-').is_some_and(|(date, revision)| {
        is_date(date) && !revision.is_empty() && revision.bytes().all(|b| b.is_ascii_digit())
    })
}

impl NewsItem {
    fn valid(&self) -> bool {
        let https = |url: &str| url.starts_with("https://");
        let slug = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        !self.id.is_empty()
            && self.id.bytes().all(slug)
            && https(&self.url)
            && self.sources.iter().flatten().all(|s| https(&s.url))
            && self
                .repo
                .as_deref()
                .is_none_or(|r| split_full_name(r).is_some())
            && self.art.starts_with("<svg")
            && self.art.len() <= MAX_ART
    }
}

fn parse_index(body: &str) -> Option<Index> {
    let mut index: Index = serde_json::from_str(body).ok()?;
    index.editions.retain(|name| is_name(name));
    index.editions.sort_unstable_by(|a, b| b.cmp(a));
    index.editions.truncate(KEEP);
    Some(index)
}

fn parse_edition(body: &str) -> Option<Edition> {
    let raw: RawEdition = serde_json::from_str(body).ok()?;
    let items: Vec<NewsItem> = raw
        .items
        .into_iter()
        .filter_map(|item| serde_json::from_value(item).ok())
        .filter(NewsItem::valid)
        .collect();
    (is_date(&raw.from) && is_date(&raw.to) && !items.is_empty()).then_some(Edition {
        from: raw.from,
        to: raw.to,
        title: raw.title,
        intro: raw.intro,
        items,
    })
}

impl<A: RepoApi> Launcher<A> {
    /// Sem `refresh`, devolve só o que está guardado. Uma falha nunca some com as edições
    /// já lidas: a interface mostra as datas, então dá para ver quando são antigas.
    pub async fn editions(&self, refresh: bool, now: i64) -> Vec<Edition> {
        let fresh = if refresh { FRESH_SECONDS } else { i64::MAX };
        let index = self
            .cached("news:index", fresh, now, |etag| {
                self.news_file("index.json", etag, refresh, parse_index)
            })
            .await;
        let Ok(index) = index else {
            return Vec::new();
        };
        let mut editions = Vec::new();
        for name in &index.value.editions {
            let file = format!("editions/{name}.json");
            let edition = self
                .cached(&format!("news:{name}"), i64::MAX, now, |etag| {
                    self.news_file(&file, etag, refresh, parse_edition)
                })
                .await;
            // Um arquivo com problema não impede os outros.
            if let Ok(edition) = edition {
                editions.push(edition.value);
            }
        }
        editions
    }

    async fn news_file<T>(
        &self,
        file: &str,
        etag: Option<String>,
        refresh: bool,
        parse: fn(&str) -> Option<T>,
    ) -> Result<Fetched<T>, ApiError> {
        if !refresh {
            return Err(ApiError::Offline);
        }
        Ok(match self.api.news(file, etag.as_deref()).await? {
            Fetched::NotModified => Fetched::NotModified,
            Fetched::Modified { value, etag } => Fetched::Modified {
                value: parse(&value)
                    .ok_or_else(|| ApiError::Unexpected(format!("{file} inválido")))?,
                etag,
            },
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn edition(date: &str, ids: &[&str]) -> String {
        let text = |t: &str| serde_json::json!({ "pt-BR": t, "en": t });
        let items: Vec<_> = ids
            .iter()
            .map(|id| {
                serde_json::json!({
                    "id": id, "topic": "tools", "source": "Fonte", "url": "https://exemplo.com",
                    "title": text(id), "summary": text("r"),
                    "body": { "pt-BR": ["a"], "en": ["a"] }, "art": "<svg/>",
                })
            })
            .collect();
        serde_json::json!({
            "from": date, "to": date, "title": text("t"), "intro": text("i"), "items": items,
        })
        .to_string()
    }

    #[test]
    fn indice_ordena_limita_e_recusa_caminhos() {
        let names: Vec<String> = (1..=20).map(|d| format!("2026-12-{d:02}-1")).collect();
        let mut all = names.clone();
        all.extend(["../segredo-1", "2026-13-01-1", "2026-12-24", "x"].map(String::from));
        let index = parse_index(&serde_json::json!({ "editions": all }).to_string()).unwrap();
        assert_eq!(index.editions.len(), KEEP);
        assert_eq!(index.editions[0], "2026-12-20-1");
        assert!(index.editions.iter().all(|name| names.contains(name)));
    }

    #[test]
    fn noticia_invalida_nao_derruba_a_edicao() {
        let mut raw: serde_json::Value =
            serde_json::from_str(&edition("2026-12-24", &["boa", "link", "tema", "arte"])).unwrap();
        raw["items"][1]["url"] = "file:///C:/x".into();
        raw["items"][2]["topic"] = "futuro".into();
        raw["items"][3]["art"] = "<html>".into();
        let parsed = parse_edition(&raw.to_string()).unwrap();
        assert_eq!(parsed.items.len(), 1);
        assert_eq!(parsed.items[0].id, "boa");
        raw["to"] = "2026-99-01".into();
        assert!(parse_edition(&raw.to_string()).is_none());
    }
}

//! Assistente: o agente do usuário traduz a conversa em buscas, e o Tensora busca no GitHub.
//! O agente não vê os resultados, então nenhum texto de repositório chega a ele.

use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tensora_agents::{Agent, Model};
use tensora_domain::{Repo, SearchParams};

use crate::{AppError, Launcher, RepoApi, library::blocking, reading::json_in};

/// Sem conta, o GitHub aceita 10 buscas por minuto.
const MAX_SEARCHES: usize = 3;
const MAX_REPOS: usize = 12;
const MAX_TURNS: usize = 8;
const MAX_CHARS: usize = 2000;

const INSTRUCTIONS: &str = r#"You are the search assistant of Tensora, an app for discovering GitHub repositories.
Turn the user's last message into GitHub repository searches. The app runs them and shows the results; you never see the results.

Answer only with this JSON, no other text:
{"reply": "...", "searches": [{"text": "", "language": "", "topic": "", "minStars": 0, "createdAfter": ""}]}

Rules:
- reply: one or two short sentences, in the language of the user's last message, saying what you searched for. Do not name repositories or claim results exist.
- searches: 1 to 3 different ways to find what was asked, best first. Use an empty list only when the message is not about finding projects, or is too vague; then use reply to help or ask one question.
- text: 1 to 3 English keywords. GitHub requires all of them to match, so fewer is better. May be empty when topic is set.
- language: a programming language, only if the user asked for one. topic: one GitHub topic, lowercase with hyphens.
- minStars: 0 for niche requests, 50 or more for common ones. createdAfter: YYYY-MM-DD, only if the user wants recent projects.
- Use the earlier turns to understand follow-ups such as "only in Python".
"#;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AssistantSearch {
    pub text: String,
    pub language: String,
    pub topic: String,
    pub min_stars: u32,
    pub created_after: String,
}

impl AssistantSearch {
    fn params(&self) -> SearchParams {
        SearchParams {
            text: self.text.clone(),
            language: self.language.clone(),
            topic: self.topic.clone(),
            min_stars: self.min_stars,
            created_after: self.created_after.clone(),
            page: 1,
        }
    }
}

/// Uma pergunta já respondida.
#[derive(Debug, Deserialize)]
pub struct Turn {
    pub question: String,
    pub reply: String,
    pub searches: Vec<AssistantSearch>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Answer {
    pub reply: String,
    pub searches: Vec<AssistantSearch>,
    pub repos: Vec<Repo>,
}

/// Só uma pergunta por vez. Guarda como cancelar a que está em andamento.
#[derive(Default)]
pub(crate) struct ActiveQuestion(Mutex<Arc<AtomicBool>>);

impl ActiveQuestion {
    pub(crate) fn cancel(&self) {
        self.0.lock().unwrap().store(true, Ordering::Relaxed);
    }

    pub(crate) fn start(&self) -> Arc<AtomicBool> {
        let stop = Arc::new(AtomicBool::new(false));
        let previous = std::mem::replace(&mut *self.0.lock().unwrap(), stop.clone());
        previous.store(true, Ordering::Relaxed);
        stop
    }
}

impl<A> Launcher<A> {
    pub fn cancel_question(&self) {
        self.question.cancel();
    }

    pub async fn agent_models(&self, agent: Agent) -> Result<Vec<Model>, AppError> {
        let (home, dir) = (self.paths.agents.clone(), self.assistant_dir());
        blocking(move || Ok(tensora_agents::models(agent, &home, &dir))).await
    }

    pub(crate) fn assistant_dir(&self) -> PathBuf {
        self.paths.sources.with_file_name("assistant")
    }
}

impl<A: RepoApi> Launcher<A> {
    pub async fn ask(
        &self,
        agent: Agent,
        model: Option<String>,
        history: &[Turn],
        question: &str,
        today: &str,
        now: i64,
    ) -> Result<Answer, AppError> {
        let stop = self.question.start();
        let (home, dir) = (self.paths.agents.clone(), self.assistant_dir());
        let prompt = prompt(history, question, today);
        let flag = stop.clone();
        let text = blocking(move || {
            Ok(tensora_agents::ask(
                agent,
                model.as_deref(),
                &home,
                &dir,
                prompt,
                &flag,
            )?)
        })
        .await?;
        let (reply, searches) = parse(&text).ok_or(AppError::AgentUnclear)?;

        let (mut lists, mut failure) = (Vec::new(), None);
        for search in &searches {
            if stop.load(Ordering::Relaxed) {
                return Err(AppError::Cancelled);
            }
            match self.search(&search.params(), now).await {
                Ok(found) => lists.push(found.results.repos),
                Err(error) => failure = Some(error),
            }
        }
        // Uma busca que falhou não esconde as que deram certo.
        if let (true, Some(error)) = (lists.is_empty(), failure) {
            return Err(error);
        }
        Ok(Answer {
            reply,
            searches,
            repos: merge(lists),
        })
    }
}

fn prompt(history: &[Turn], question: &str, today: &str) -> String {
    let cut = |text: &str| text.chars().take(MAX_CHARS).collect::<String>();
    let mut turns = Vec::new();
    for turn in &history[history.len().saturating_sub(MAX_TURNS)..] {
        turns.push(json!({ "user": cut(&turn.question) }));
        turns
            .push(json!({ "assistant": { "reply": cut(&turn.reply), "searches": turn.searches } }));
    }
    turns.push(json!({ "user": cut(question) }));
    let turns = Value::from(turns);
    format!("{INSTRUCTIONS}\nToday: {today}\nConversation:\n{turns}\n")
}

/// Aceita texto em volta do JSON e campos ausentes ou de outro tipo.
fn parse(text: &str) -> Option<(String, Vec<AssistantSearch>)> {
    let value = json_in(text)?;
    let reply = value["reply"].as_str()?.trim().to_owned();
    let field = |search: &Value, name: &str| -> String {
        let text = search[name].as_str().unwrap_or_default().trim();
        text.chars().take(100).collect()
    };
    let mut searches: Vec<AssistantSearch> = Vec::new();
    for item in value["searches"].as_array().into_iter().flatten() {
        let search = AssistantSearch {
            text: field(item, "text"),
            language: field(item, "language"),
            topic: field(item, "topic"),
            min_stars: item["minStars"].as_u64().unwrap_or(0).min(1_000_000) as u32,
            created_after: Some(field(item, "createdAfter"))
                .filter(|d| is_date(d))
                .unwrap_or_default(),
        };
        if search != AssistantSearch::default() && !searches.contains(&search) {
            searches.push(search);
        }
    }
    searches.truncate(MAX_SEARCHES);
    (!reply.is_empty()).then_some((reply, searches))
}

fn is_date(text: &str) -> bool {
    text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

/// Intercala as listas, para a melhor de cada busca aparecer primeiro.
fn merge(lists: Vec<Vec<Repo>>) -> Vec<Repo> {
    let mut lists: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    let (mut seen, mut repos) = (HashSet::new(), Vec::new());
    loop {
        let row: Vec<Repo> = lists.iter_mut().filter_map(Iterator::next).collect();
        if row.is_empty() {
            return repos;
        }
        for repo in row {
            if repos.len() == MAX_REPOS {
                return repos;
            }
            if seen.insert(repo.id) {
                repos.push(repo);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_a_resposta_com_texto_em_volta() {
        let text = "Claro!\n```json\n{\"reply\":\" Buscando CRMs. \",\"searches\":[{\"text\":\"crm\",\"minStars\":50,\"language\":null},{},{\"text\":\"crm\",\"minStars\":50},{\"topic\":\"crm\"},{\"text\":\"a\"},{\"text\":\"b\"}]}\n```";
        let (reply, searches) = parse(text).unwrap();
        assert_eq!(reply, "Buscando CRMs.");
        assert_eq!(searches.len(), MAX_SEARCHES);
        assert_eq!(
            (searches[0].text.as_str(), searches[0].min_stars),
            ("crm", 50)
        );
        assert_eq!(searches[1].topic, "crm");
        assert!(is_date("2026-01-31") && !is_date("2026-1-31") && !is_date("ano passado"));
        assert!(parse("não sei").is_none());
        assert!(parse("} {").is_none());
    }

    #[test]
    fn conversa_leva_so_as_ultimas_perguntas() {
        let turn = |i: usize| Turn {
            question: format!("pergunta-{i}."),
            reply: "ok".into(),
            searches: vec![],
        };
        let history: Vec<_> = (0..12).map(turn).collect();
        let text = prompt(&history, "só em Python \"agora\"", "2026-12-23");
        assert!(!text.contains("pergunta-3.") && text.contains("pergunta-4."));
        assert!(text.contains(r#"só em Python \"agora\""#) && text.contains("Today: 2026-12-23"));
    }

    #[test]
    fn nova_pergunta_cancela_a_anterior() {
        let active = ActiveQuestion::default();
        let first = active.start();
        let second = active.start();
        assert!(first.load(Ordering::Relaxed) && !second.load(Ordering::Relaxed));
    }

    #[test]
    fn intercala_sem_repetir() {
        let repo = |id: u64| -> Repo {
            serde_json::from_value(json!({
                "id": id, "fullName": "a/b", "url": "", "avatarUrl": "", "stars": 0, "topics": [],
                "forks": 0, "openIssues": 0, "sizeKb": 0, "archived": false
            }))
            .unwrap()
        };
        let merged = merge(vec![vec![repo(1), repo(2)], vec![repo(2), repo(3)], vec![]]);
        assert_eq!(merged.iter().map(|r| r.id).collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(merge(vec![(0..40).map(repo).collect()]).len(), MAX_REPOS);
    }
}

//! XP e conquistas locais. Um erro aqui nunca atrapalha a ação que deu os pontos.

use std::{collections::BTreeSet, path::PathBuf};

use serde::Serialize;
use tensora_agents::Agent;
use tensora_domain::{
    Achievement, OLD_PROJECT_SECONDS, Project, Rank, Rarity, XpKind, level_for, rank_for,
    xp_for_level,
};
use tensora_storage::XpEvent;

use crate::{AppError, Launcher, extensions::agents_of, library::blocking};

const RECENT: u32 = 8;

/// O que uma ação rendeu.
#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reward {
    pub xp: i64,
    /// Nível novo, se subiu.
    pub level: Option<u32>,
    pub achievements: Vec<Unlocked>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unlocked {
    pub id: Achievement,
    pub rarity: Rarity,
}

impl Reward {
    pub fn is_empty(&self) -> bool {
        self.xp == 0 && self.achievements.is_empty()
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementView {
    pub id: Achievement,
    pub rarity: Rarity,
    pub goal: i64,
    pub current: i64,
    pub unlocked_at: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gain {
    pub kind: String,
    pub origin: String,
    pub points: i64,
    pub at: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressView {
    pub xp: i64,
    pub level: u32,
    pub rank: Rank,
    pub level_xp: i64,
    pub next_level_xp: i64,
    pub achievements: Vec<AchievementView>,
    pub recent: Vec<Gain>,
}

impl<A> Launcher<A> {
    pub async fn progress(&self, now: i64) -> Result<ProgressView, AppError> {
        // Reconhece o que foi feito antes de as conquistas existirem.
        self.unlock_reached(now).await?;
        let xp = self.storage.xp_total().await?;
        let level = level_for(xp);
        let unlocked = self.storage.achievements().await?;
        let mut achievements = Vec::new();
        for id in Achievement::ALL {
            let unlocked_at = unlocked
                .iter()
                .find(|(name, _)| name == id.id())
                .map(|(_, at)| *at);
            let current = match unlocked_at {
                Some(_) => id.goal(),
                None => self.count_for(id).await?.min(id.goal()),
            };
            achievements.push(AchievementView {
                id,
                rarity: id.rarity(),
                goal: id.goal(),
                current,
                unlocked_at,
            });
        }
        let recent = self.storage.xp_recent(RECENT).await?;
        Ok(ProgressView {
            xp,
            level,
            rank: rank_for(level),
            level_xp: xp_for_level(level),
            next_level_xp: xp_for_level(level + 1),
            achievements,
            recent: recent
                .into_iter()
                .map(|e| Gain {
                    kind: e.kind,
                    origin: e.origin,
                    points: e.points,
                    at: e.at,
                })
                .collect(),
        })
    }

    async fn count_for(&self, achievement: Achievement) -> Result<i64, AppError> {
        Ok(match achievement {
            Achievement::FirstClone => self.storage.projects().await?.len() as i64,
            Achievement::Polyglot => self.storage.xp_count(XpKind::Language.id()).await?,
            Achievement::Collector => self.storage.xp_count(XpKind::Open.id()).await?,
            // Depende do projeto aberto, não de uma contagem.
            Achievement::Archaeologist => 0,
            Achievement::DoubleAgent => {
                let rows = self.storage.extensions().await?;
                let mut agents: BTreeSet<Agent> = rows.iter().flat_map(agents_of).collect();
                if !self.storage.plugins().await?.is_empty() {
                    agents.insert(Agent::ClaudeCode);
                }
                agents.len() as i64
            }
        })
    }

    async fn unlock_reached(&self, now: i64) -> Result<Vec<Unlocked>, AppError> {
        let mut list = Vec::new();
        for id in Achievement::ALL {
            if self.count_for(id).await? >= id.goal() {
                self.unlock(id, now, &mut list).await?;
            }
        }
        Ok(list)
    }

    async fn unlock(
        &self,
        id: Achievement,
        now: i64,
        list: &mut Vec<Unlocked>,
    ) -> Result<(), AppError> {
        if self.storage.achievement_unlock(id.id(), now).await? {
            list.push(Unlocked {
                id,
                rarity: id.rarity(),
            });
        }
        Ok(())
    }

    async fn reward(
        &self,
        events: &[(XpKind, String)],
        archaeologist: bool,
        now: i64,
    ) -> Result<Reward, AppError> {
        let mut xp = 0;
        for (kind, origin) in events {
            let event = XpEvent {
                kind: kind.id().to_owned(),
                origin: origin.clone(),
                points: kind.points(),
                at: now,
            };
            xp += self.storage.xp_record(&event, kind.per_day()).await?;
        }
        let total = self.storage.xp_total().await?;
        let level = level_for(total);
        let mut achievements = self.unlock_reached(now).await?;
        if archaeologist {
            self.unlock(Achievement::Archaeologist, now, &mut achievements)
                .await?;
        }
        Ok(Reward {
            xp,
            level: (level > level_for(total - xp)).then_some(level),
            achievements,
        })
    }

    pub(crate) async fn reward_clone(&self, now: i64) -> Reward {
        self.reward(&[], false, now).await.unwrap_or_default()
    }

    pub(crate) async fn reward_extension(&self, source: &str, now: i64) -> Reward {
        let events = [(XpKind::Extension, source.to_lowercase())];
        self.reward(&events, false, now).await.unwrap_or_default()
    }

    /// Abrir no editor ou no agente. Abrir só a pasta não conta.
    pub(crate) async fn reward_open(&self, project: &Project, now: i64) -> Reward {
        let mut events = vec![(XpKind::Open, project.full_name.to_lowercase())];
        if let Some(language) = &project.language {
            events.push((XpKind::Language, language.clone()));
        }
        let path = PathBuf::from(&project.path);
        let last = blocking(move || Ok(tensora_git::last_commit_time(&path))).await;
        let old = last
            .ok()
            .flatten()
            .is_some_and(|at| now - at >= OLD_PROJECT_SECONDS);
        self.reward(&events, old, now).await.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::launcher_in;

    #[tokio::test]
    async fn abrir_projetos_rende_xp_nivel_e_conquistas() {
        let dir = tempfile::tempdir().unwrap();
        let app = launcher_in(dir.path()).await;
        let repo = dir.path().join("r");
        std::fs::create_dir(&repo).unwrap();
        std::fs::write(repo.join("a"), "a").unwrap();
        tensora_git::commit_all(&repo).unwrap();
        let project = |name: &str, language: &str| Project {
            id: 1,
            full_name: name.into(),
            description: None,
            language: Some(language.into()),
            path: repo.to_str().unwrap().into(),
            cloned_at: 0,
            last_used_at: None,
        };
        let now = tensora_git::last_commit_time(&repo).unwrap();

        let first = app.reward_open(&project("X/a", "Rust"), now).await;
        assert_eq!((first.xp, first.level), (150, Some(2)));
        assert!(
            app.reward_open(&project("x/A", "Rust"), now)
                .await
                .is_empty()
        );

        // Dois anos depois, o mesmo projeto sem commits novos vale o Arqueólogo.
        let later = now + OLD_PROJECT_SECONDS;
        let old = app.reward_open(&project("x/b", "Go"), later).await;
        assert_eq!(old.achievements[0].id, Achievement::Archaeologist);
        for language in ["C", "Zig"] {
            app.reward_open(&project(language, language), later).await;
        }
        let fifth = app.reward_open(&project("x/e", "Ruby"), later).await;
        // Quarta abertura do dia: sem os 50 da abertura, mas a linguagem nova vale.
        assert_eq!(fifth.xp, 100);
        assert_eq!(fifth.achievements[0].id, Achievement::Polyglot);

        let view = app.progress(later).await.unwrap();
        assert_eq!((view.xp, view.level), (700, 4));
        let collector = &view.achievements[2];
        assert_eq!(
            (collector.current, collector.goal, collector.unlocked_at),
            (5, 10, None)
        );
        assert_eq!(view.recent[0].points, 100);
    }

    #[tokio::test]
    async fn extensao_pontua_uma_vez_por_repositorio() {
        let dir = tempfile::tempdir().unwrap();
        let app = launcher_in(dir.path()).await;
        assert_eq!(app.reward_extension("X/y", 1).await.xp, 50);
        assert_eq!(app.reward_extension("x/Y", 2).await.xp, 0);
        assert!(app.reward_clone(3).await.is_empty());
    }
}

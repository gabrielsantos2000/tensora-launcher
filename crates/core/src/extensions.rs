//! Skills para agentes: busca no repositório, revisão, instalação e manutenção.

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use serde::Serialize;
use tensora_agents::{
    Action, Agent, AgentHome, AgentStatus, FileHashes, InstallPlan, Managed, Marketplace,
    PluginPlan, Scope, Skill, Step,
};
use tensora_domain::{CloneProgress, split_full_name};
use tensora_storage::ExtensionRow;

use crate::{
    AppError, Launcher, Reward,
    library::{blocking, github_url},
};

/// Pastas usadas pelo launcher.
pub struct Paths {
    /// Cópias temporárias dos repositórios, só para ler as skills.
    pub sources: PathBuf,
    pub agents: AgentHome,
    /// Nome do app no cofre de senhas do sistema.
    pub secrets: String,
}

/// Só um plano espera confirmação por vez: o último revisado.
#[derive(Default)]
pub(crate) struct PendingPlan {
    next: AtomicU64,
    plan: Mutex<Option<Pending>>,
}

struct Pending {
    id: u64,
    source: String,
    commit: String,
    work: Work,
}

pub(crate) enum Work {
    Skills {
        plan: InstallPlan,
        project: Option<PathBuf>,
    },
    Plugin(Box<PluginPlan>),
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillSource {
    pub commit: String,
    pub skills: Vec<Skill>,
    /// Plugins do Claude Code, se o repositório for um catálogo.
    pub plugins: Option<Marketplace>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    pub id: u64,
    pub source: String,
    pub commit: String,
    pub steps: Vec<Step>,
    pub plugin: bool,
    /// Comandos que serão executados, quando a instalação usa a CLI do agente.
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ExtensionState {
    Ok,
    Modified,
    Missing,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Extension {
    pub id: i64,
    pub source: String,
    pub commit: String,
    pub name: String,
    pub agents: Vec<Agent>,
    pub project_path: Option<String>,
    pub path: String,
    pub state: ExtensionState,
}

pub(crate) fn text(path: &Path) -> Result<String, AppError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| AppError::unexpected("caminho não é UTF-8"))
}

pub(crate) fn json<T: Serialize>(value: &T) -> Result<String, AppError> {
    serde_json::to_string(value).map_err(AppError::unexpected)
}

pub(crate) fn agents_of(row: &ExtensionRow) -> Vec<Agent> {
    serde_json::from_str(&row.agents).unwrap_or_default()
}

fn files_of(row: &ExtensionRow) -> FileHashes {
    serde_json::from_str(&row.files).unwrap_or_default()
}

fn trash(path: &Path) -> io::Result<()> {
    trash::delete(path).map_err(io::Error::other)
}

impl<A> Launcher<A> {
    pub fn agents(&self) -> Vec<AgentStatus> {
        self.paths.agents.detect()
    }

    pub(crate) fn source_dir(&self, full_name: &str) -> Result<PathBuf, AppError> {
        let (owner, name) = split_full_name(full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        Ok(self.paths.sources.join(owner).join(name))
    }

    /// Baixa a versão atual do repositório para uma pasta do app e lê as skills.
    pub async fn find_skills(
        &self,
        full_name: &str,
        on_progress: impl FnMut(CloneProgress) + Send + 'static,
    ) -> Result<SkillSource, AppError> {
        self.find_skills_at(github_url(full_name), full_name, on_progress)
            .await
    }

    async fn find_skills_at(
        &self,
        url: String,
        full_name: &str,
        mut on_progress: impl FnMut(CloneProgress) + Send + 'static,
    ) -> Result<SkillSource, AppError> {
        let dir = self.source_dir(full_name)?;
        let active = self.active.start(&skills_key(full_name))?;
        blocking(move || {
            on_progress(CloneProgress::Connecting);
            let latest = tensora_git::remote_head(&url)?;
            if tensora_git::head_commit(&dir) != Some(latest) {
                if dir.exists() {
                    fs::remove_dir_all(&dir).map_err(AppError::unexpected)?;
                }
                if let Some(parent) = dir.parent() {
                    fs::create_dir_all(parent).map_err(AppError::unexpected)?;
                }
                tensora_git::snapshot(&url, &dir, &active.cancelled, &mut on_progress)?;
            }
            read_source(&dir)
        })
        .await
    }

    pub fn cancel_find_skills(&self, full_name: &str) {
        self.cancel_clone(&skills_key(full_name));
    }

    /// Mostra o que seria instalado. Nada muda até `apply_plan`.
    pub async fn plan_skills(
        &self,
        full_name: &str,
        dirs: Vec<String>,
        agents: Vec<Agent>,
        project: Option<i64>,
    ) -> Result<PlanView, AppError> {
        let project = match project {
            Some(id) => Some(self.project_path(id).await?),
            None => None,
        };
        self.make_plan(full_name, dirs, agents, project).await
    }

    async fn make_plan(
        &self,
        full_name: &str,
        dirs: Vec<String>,
        agents: Vec<Agent>,
        project: Option<PathBuf>,
    ) -> Result<PlanView, AppError> {
        let managed: BTreeMap<PathBuf, Managed> = self
            .storage
            .extensions()
            .await?
            .into_iter()
            .map(|row| {
                let files = files_of(&row);
                (
                    PathBuf::from(row.path),
                    Managed {
                        source: row.source,
                        files,
                    },
                )
            })
            .collect();
        let (root, home) = (self.source_dir(full_name)?, self.paths.agents.clone());
        let scope = project.clone().map_or(Scope::User, Scope::Project);
        let source = full_name.to_owned();
        let (commit, plan) = blocking(move || {
            let found = read_source(&root)?;
            let skills = found
                .skills
                .into_iter()
                .filter(|s| dirs.contains(&s.dir))
                .collect();
            let plan =
                tensora_agents::plan(&home, &root, &source, skills, &agents, &scope, &managed)?;
            Ok((found.commit, plan))
        })
        .await?;

        let steps = plan.steps.clone();
        Ok(self.hold(
            full_name,
            commit,
            steps,
            Vec::new(),
            Work::Skills { plan, project },
        ))
    }

    /// Guarda o plano que o usuário vai revisar.
    pub(crate) fn hold(
        &self,
        source: &str,
        commit: String,
        steps: Vec<Step>,
        commands: Vec<String>,
        work: Work,
    ) -> PlanView {
        let plugin = matches!(work, Work::Plugin(_));
        let id = self.pending.next.fetch_add(1, Ordering::Relaxed);
        let source = source.to_owned();
        *self.pending.plan.lock().unwrap() = Some(Pending {
            id,
            source: source.clone(),
            commit: commit.clone(),
            work,
        });
        PlanView {
            id,
            source,
            commit,
            steps,
            plugin,
            commands,
        }
    }

    /// Instala exatamente o plano revisado.
    pub async fn apply_plan(&self, id: u64, now: i64) -> Result<Reward, AppError> {
        let pending = self.pending.plan.lock().unwrap().take_if(|p| p.id == id);
        let pending = pending.ok_or(AppError::PlanOutdated)?;
        let (plan, project) = match pending.work {
            Work::Skills { plan, project } => (plan, project),
            Work::Plugin(plan) => return self.apply_plugin(*plan, pending.commit, now).await,
        };

        let known: BTreeMap<String, ExtensionRow> = self
            .storage
            .extensions()
            .await?
            .into_iter()
            .map(|r| (r.path.clone(), r))
            .collect();
        let mut rows = Vec::new();
        for step in &plan.steps {
            let path = text(&step.target)?;
            let old = known.get(&path);
            // Conflitos, e cópias iguais que não são nossas, continuam fora do nosso controle.
            if step.action == Action::Conflict || (step.action == Action::UpToDate && old.is_none())
            {
                continue;
            }
            let mut agents = old.map(agents_of).unwrap_or_default();
            agents.extend(&step.agents);
            agents.sort();
            agents.dedup();
            rows.push(ExtensionRow {
                id: 0,
                source: pending.source.clone(),
                commit_id: pending.commit.clone(),
                name: step.skill.name.clone(),
                dir: step.skill.dir.clone(),
                agents: json(&agents)?,
                project_path: project.as_deref().map(text).transpose()?,
                path,
                files: json(&step.skill.hashes)?,
                installed_at: now,
            });
        }

        let new = plan.steps.iter().any(|s| s.action == Action::Install);
        let root = self.source_dir(&pending.source)?;
        let applied = blocking(move || Ok(tensora_agents::apply(&plan, &root)?)).await?;
        if let Err(error) = self.storage.extensions_put(&rows).await {
            blocking(move || {
                applied.undo();
                Ok(())
            })
            .await?;
            return Err(error.into());
        }
        blocking(move || {
            applied.finish(|old| trash(old).is_ok());
            Ok(())
        })
        .await?;
        Ok(if new {
            self.reward_extension(&pending.source, now).await
        } else {
            Reward::default()
        })
    }

    pub async fn extensions(&self) -> Result<Vec<Extension>, AppError> {
        let rows = self.storage.extensions().await?;
        blocking(move || {
            Ok(rows
                .into_iter()
                .map(|row| Extension {
                    state: match tensora_agents::is_modified(Path::new(&row.path), &files_of(&row))
                    {
                        None => ExtensionState::Missing,
                        Some(true) => ExtensionState::Modified,
                        Some(false) => ExtensionState::Ok,
                    },
                    agents: agents_of(&row),
                    id: row.id,
                    source: row.source,
                    commit: row.commit_id,
                    name: row.name,
                    project_path: row.project_path,
                    path: row.path,
                })
                .collect())
        })
        .await
    }

    /// Commit mais novo do repositório, sem baixar nada.
    pub async fn latest_commit(&self, full_name: &str) -> Result<String, AppError> {
        self.source_dir(full_name)?;
        let url = github_url(full_name);
        blocking(move || Ok(tensora_git::remote_head(&url)?)).await
    }

    pub async fn plan_update(
        &self,
        id: i64,
        on_progress: impl FnMut(CloneProgress) + Send + 'static,
    ) -> Result<PlanView, AppError> {
        let row = self.storage.extension(id).await?;
        let found = self.find_skills(&row.source, on_progress).await?;
        self.plan_row(row, found).await
    }

    async fn plan_row(&self, row: ExtensionRow, found: SkillSource) -> Result<PlanView, AppError> {
        // A skill pode ter mudado de pasta no repositório, mas o nome identifica o destino.
        let same_name = || found.skills.iter().filter(|s| s.name == row.name);
        let skill = same_name()
            .find(|s| s.dir == row.dir)
            .or_else(|| same_name().next())
            .ok_or(AppError::SkillGone)?;
        let (dirs, agents) = (vec![skill.dir.clone()], agents_of(&row));
        self.make_plan(
            &row.source,
            dirs,
            agents,
            row.project_path.map(PathBuf::from),
        )
        .await
    }

    /// Move a skill para a Lixeira. Só funciona para o que o Tensora instalou.
    pub async fn remove_extension(&self, id: i64) -> Result<(), AppError> {
        let row = self.storage.extension(id).await?;
        blocking(move || Ok(tensora_agents::move_out(Path::new(&row.path), trash)?)).await?;
        Ok(self.storage.extension_remove(id).await?)
    }
}

fn skills_key(full_name: &str) -> String {
    format!("skills:{full_name}")
}

fn read_source(dir: &Path) -> Result<SkillSource, AppError> {
    let commit = tensora_git::head_commit(dir).ok_or(AppError::PlanOutdated)?;
    let skills = tensora_agents::scan(dir).map_err(AppError::unexpected)?;
    Ok(SkillSource {
        commit,
        skills,
        plugins: tensora_agents::scan_plugins(dir),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::launcher_in;

    fn origin(root: &Path, script: &str) -> String {
        let path = root.join("origin");
        fs::create_dir_all(path.join("skills/a")).unwrap();
        fs::write(
            path.join("skills/a/SKILL.md"),
            "---\nname: a\ndescription: b\n---\n",
        )
        .unwrap();
        fs::write(path.join("skills/a/x.sh"), script).unwrap();
        tensora_git::commit_all(&path).unwrap();
        path.to_str().unwrap().to_owned()
    }

    #[tokio::test]
    async fn instala_atualiza_e_registra() {
        let dir = tempfile::tempdir().unwrap();
        let app = launcher_in(dir.path()).await;
        let url = origin(dir.path(), "echo 1\n");
        let found = app
            .find_skills_at(url.clone(), "x/y", |_| {})
            .await
            .unwrap();
        assert_eq!(found.skills.len(), 1);

        let agents = vec![Agent::ClaudeCode, Agent::OpenCode];
        let plan = app
            .plan_skills("x/y", vec!["skills/a".into()], agents, None)
            .await
            .unwrap();
        assert!(app.extensions().await.unwrap().is_empty());
        app.apply_plan(plan.id, 1).await.unwrap();
        // O mesmo plano não pode ser aplicado duas vezes.
        assert_eq!(
            app.apply_plan(plan.id, 1).await,
            Err(AppError::PlanOutdated)
        );

        let list = app.extensions().await.unwrap();
        assert_eq!((list.len(), list[0].state), (1, ExtensionState::Ok));
        assert_eq!(list[0].agents, [Agent::ClaudeCode, Agent::OpenCode]);
        let script = Path::new(&list[0].path).join("x.sh");
        // Sem conversão de fim de linha, que quebraria scripts.
        assert_eq!(fs::read(&script).unwrap(), b"echo 1\n");

        origin(dir.path(), "echo 2\n");
        let found = app.find_skills_at(url, "x/y", |_| {}).await.unwrap();
        assert_ne!(found.commit, list[0].commit);
        let row = app.storage.extension(list[0].id).await.unwrap();
        let plan = app.plan_row(row, found).await.unwrap();
        assert_eq!(plan.steps[0].action, Action::Replace);
        app.apply_plan(plan.id, 2).await.unwrap();
        assert_eq!(fs::read(&script).unwrap(), b"echo 2\n");
        let after = app.extensions().await.unwrap();
        assert_eq!((after.len(), after[0].id), (1, list[0].id));

        fs::write(&script, "editado").unwrap();
        assert_eq!(
            app.extensions().await.unwrap()[0].state,
            ExtensionState::Modified
        );
        fs::remove_dir_all(&after[0].path).unwrap();
        assert_eq!(
            app.extensions().await.unwrap()[0].state,
            ExtensionState::Missing
        );
        app.remove_extension(after[0].id).await.unwrap();
        assert!(app.extensions().await.unwrap().is_empty());
    }
}

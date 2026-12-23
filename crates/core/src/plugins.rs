//! Plugins do Claude Code: mesma revisão das skills, instalação pela CLI oficial.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use serde::Serialize;
use tensora_agents::{
    Action, AgentError, ClaudeCli, InstalledPlugin, ManagedPlugin, PluginPlan, Scope, plan_plugin,
    scan_plugins,
};
use tensora_domain::CloneProgress;
use tensora_storage::PluginRow;

use crate::{
    AppError, Launcher, Reward,
    extensions::{PlanView, Work, json, text},
    library::blocking,
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PluginState {
    Ok,
    Disabled,
    Missing,
    /// O Claude Code não respondeu.
    Unknown,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPluginView {
    pub id: i64,
    pub source: String,
    pub commit: String,
    pub plugin_id: String,
    pub project_path: Option<String>,
    pub state: PluginState,
}

fn scope_of(row: &PluginRow) -> Scope {
    match row.project_path.as_str() {
        "" => Scope::User,
        path => Scope::Project(path.into()),
    }
}

fn project_text(scope: &Scope) -> Result<String, AppError> {
    match scope {
        Scope::User => Ok(String::new()),
        Scope::Project(path) => text(path),
    }
}

impl<A> Launcher<A> {
    pub async fn plan_plugin(
        &self,
        full_name: &str,
        name: String,
        project: Option<i64>,
    ) -> Result<PlanView, AppError> {
        let scope = match project {
            Some(id) => Scope::Project(self.project_path(id).await?),
            None => Scope::User,
        };
        self.make_plugin_plan(full_name, name, scope).await
    }

    async fn make_plugin_plan(
        &self,
        full_name: &str,
        name: String,
        scope: Scope,
    ) -> Result<PlanView, AppError> {
        let project = project_text(&scope)?;
        let rows = self.storage.plugins().await?;
        let (root, home) = (self.source_dir(full_name)?, self.paths.agents.clone());
        let source = full_name.to_owned();
        let (commit, plan) = blocking(move || {
            let commit = tensora_git::head_commit(&root).ok_or(AppError::PlanOutdated)?;
            let market = scan_plugins(&root).ok_or(AppError::SkillGone)?;
            let plugin = market
                .plugins
                .iter()
                .find(|p| p.item.name == name)
                .ok_or(AppError::SkillGone)?;
            let id = format!("{name}@{}", market.name);
            let managed = rows
                .iter()
                .find(|r| r.plugin_id == id && r.project_path == project && r.source == source)
                .map(|r| ManagedPlugin {
                    commit: r.commit_id.clone(),
                    files: serde_json::from_str(&r.files).unwrap_or_default(),
                });
            let cli = ClaudeCli::find(&home)?;
            let plan = plan_plugin(
                &root,
                &source,
                &commit,
                &market.name,
                plugin,
                &scope,
                &cli.marketplaces()?,
                &cli.plugins(&scope)?,
                managed.as_ref(),
            )?;
            Ok((commit, plan))
        })
        .await?;

        let commands = match plan.step.action {
            Action::Install | Action::Replace => plan
                .commands
                .iter()
                .map(|c| format!("claude {}", c.join(" ")))
                .collect(),
            _ => Vec::new(),
        };
        let steps = vec![plan.step.clone()];
        Ok(self.hold(
            full_name,
            commit,
            steps,
            commands,
            Work::Plugin(Box::new(plan)),
        ))
    }

    pub(crate) async fn apply_plugin(
        &self,
        plan: PluginPlan,
        commit: String,
        now: i64,
    ) -> Result<Reward, AppError> {
        if plan.step.action == Action::Conflict {
            return Ok(Reward::default());
        }
        let row = PluginRow {
            id: 0,
            source: plan.source.clone(),
            commit_id: commit.clone(),
            plugin_id: plan.id.clone(),
            project_path: project_text(&plan.scope)?,
            files: json(&plan.files)?,
            installed_at: now,
        };
        let home = self.paths.agents.clone();
        let new = plan.step.action == Action::Install;
        let (id, scope) = (plan.id.clone(), plan.scope.clone());
        let cli = blocking(move || {
            let cli = ClaudeCli::find(&home)?;
            cli.apply(&plan, &commit, tensora_git::head_commit)?;
            Ok(cli)
        })
        .await?;
        if let Err(error) = self.storage.plugin_put(&row).await {
            if new {
                // Sem registro, o plugin ficaria instalado e fora do nosso controle.
                blocking(move || Ok(cli.uninstall(&id, &scope)?)).await?;
            }
            return Err(error.into());
        }
        Ok(if new {
            self.reward_extension(&row.source, now).await
        } else {
            Reward::default()
        })
    }

    pub async fn plugins(&self) -> Result<Vec<InstalledPluginView>, AppError> {
        let rows = self.storage.plugins().await?;
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let home = self.paths.agents.clone();
        blocking(move || {
            let cli = ClaudeCli::find(&home).ok();
            // Uma consulta por projeto, não por plugin.
            let mut seen: BTreeMap<String, Option<Vec<InstalledPlugin>>> = BTreeMap::new();
            Ok(rows
                .into_iter()
                .map(|row| {
                    let scope = scope_of(&row);
                    let gone =
                        !row.project_path.is_empty() && !Path::new(&row.project_path).is_dir();
                    let installed = seen.entry(row.project_path.clone()).or_insert_with(|| {
                        if gone {
                            Some(Vec::new())
                        } else {
                            cli.as_ref()?.plugins(&scope).ok()
                        }
                    });
                    let state = match installed {
                        None => PluginState::Unknown,
                        Some(list) => match list.iter().find(|p| p.is(&row.plugin_id, &scope)) {
                            None => PluginState::Missing,
                            Some(p) if !p.enabled => PluginState::Disabled,
                            Some(_) => PluginState::Ok,
                        },
                    };
                    InstalledPluginView {
                        id: row.id,
                        source: row.source,
                        commit: row.commit_id,
                        plugin_id: row.plugin_id,
                        project_path: Some(row.project_path).filter(|p| !p.is_empty()),
                        state,
                    }
                })
                .collect())
        })
        .await
    }

    pub async fn plan_plugin_update(
        &self,
        id: i64,
        on_progress: impl FnMut(CloneProgress) + Send + 'static,
    ) -> Result<PlanView, AppError> {
        let row = self.storage.plugin(id).await?;
        let found = self.find_skills(&row.source, on_progress).await?;
        let (name, market) = row.plugin_id.split_once('@').unwrap_or_default();
        // Com outro nome de catálogo, seria outro plugin.
        if found.plugins.is_none_or(|m| m.name != market) {
            return Err(AppError::SkillGone);
        }
        self.make_plugin_plan(&row.source, name.to_owned(), scope_of(&row))
            .await
    }

    pub async fn remove_plugin(&self, id: i64) -> Result<(), AppError> {
        let row = self.storage.plugin(id).await?;
        // Se a pasta do projeto sumiu, a configuração do plugin sumiu junto.
        if row.project_path.is_empty() || Path::new(&row.project_path).is_dir() {
            let (home, scope) = (self.paths.agents.clone(), scope_of(&row));
            let plugin = row.plugin_id;
            blocking(move || {
                Ok::<_, AppError>(ClaudeCli::find(&home)?.uninstall(&plugin, &scope)?)
            })
            .await?;
        }
        Ok(self.storage.plugin_remove(id).await?)
    }

    pub async fn open_in_agent(
        &self,
        id: i64,
        agent: tensora_agents::Agent,
        now: i64,
    ) -> Result<Reward, AppError> {
        let project = self.storage.project(id).await?;
        let path: PathBuf = self.project_path(id).await?;
        if !self.agents().iter().any(|a| a.agent == agent && a.command) {
            return Err(AppError::AgentMissing);
        }
        tensora_agents::open_agent(agent, &path).map_err(AgentError::from)?;
        self.mark_used(id, now).await?;
        Ok(self.reward_open(&project, now).await)
    }
}

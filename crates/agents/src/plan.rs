use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;
use similar::TextDiff;

use crate::{
    Agent, AgentError, AgentHome, FileHashes, Scope, Skill, hash_folder, skill::is_script,
};

const MAX_TEXT: usize = 64 * 1024;
const MAX_TOTAL_TEXT: usize = 4 * 1024 * 1024;

/// O que o Tensora já instalou em uma pasta, segundo o banco.
#[derive(Debug, Clone)]
pub struct Managed {
    pub source: String,
    pub files: FileHashes,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Install,
    Replace,
    /// Os arquivos no disco já são iguais.
    UpToDate,
    /// Existe algo no lugar que não veio deste repositório pelo Tensora. Nunca é alterado.
    Conflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FileStatus {
    Added,
    Changed,
    Removed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChange {
    pub path: String,
    pub status: FileStatus,
    pub script: bool,
    /// Conteúdo de um arquivo novo ou diferenças de um alterado. `None` se binário ou grande.
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub skill: Skill,
    pub agents: Vec<Agent>,
    pub target: PathBuf,
    pub action: Action,
    /// O usuário editou os arquivos instalados; substituir perde essas edições.
    pub modified: bool,
    pub changes: Vec<FileChange>,
    /// Estado do destino ao planejar, para notar mudanças antes de aplicar.
    #[serde(skip)]
    pub before: Option<FileHashes>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlan {
    pub steps: Vec<Step>,
}

/// Calcula o que seria feito, sem alterar nada.
pub fn plan(
    home: &AgentHome,
    source_root: &Path,
    source: &str,
    skills: Vec<Skill>,
    agents: &[Agent],
    scope: &Scope,
    managed: &BTreeMap<PathBuf, Managed>,
) -> Result<InstallPlan, AgentError> {
    let mut names = BTreeSet::new();
    for skill in &skills {
        if skill.problem.is_some() {
            return Err(AgentError::Unsupported(skill.name.clone()));
        }
        if !names.insert(&skill.name) {
            return Err(AgentError::DuplicateSkill(skill.name.clone()));
        }
    }

    let agents: BTreeSet<Agent> = agents.iter().copied().collect();
    let shared = agents
        .iter()
        .copied()
        .find(|a| home.opencode_reads(*a, scope));
    let mut targets: Vec<(PathBuf, Vec<Agent>)> = Vec::new();
    for agent in agents {
        // Uma segunda cópia só para o OpenCode apareceria duplicada nele.
        if let (Agent::OpenCode, Some(shared)) = (agent, shared) {
            let dir = home.skills_dir(shared, scope)?;
            if let Some((_, list)) = targets.iter_mut().find(|(d, _)| *d == dir) {
                list.push(agent);
                continue;
            }
        }
        targets.push((home.skills_dir(agent, scope)?, vec![agent]));
    }

    let mut steps = Vec::new();
    for skill in skills {
        for (dir, agents) in &targets {
            let mut target = dir.join(&skill.name);
            // Já visível para o OpenCode por outra pasta: não criamos uma segunda cópia.
            if agents[..] == [Agent::OpenCode] && target.symlink_metadata().is_err() {
                for other in Agent::ALL
                    .into_iter()
                    .filter(|a| home.opencode_reads(*a, scope))
                {
                    let visible = home.skills_dir(other, scope)?.join(&skill.name);
                    if hash_folder(&visible).is_ok_and(|current| current == skill.hashes) {
                        target = visible;
                        break;
                    }
                }
            }
            steps.push(step(source_root, source, &skill, target, agents, managed)?);
        }
    }
    Ok(InstallPlan { steps })
}

fn step(
    source_root: &Path,
    source: &str,
    skill: &Skill,
    target: PathBuf,
    agents: &[Agent],
    managed: &BTreeMap<PathBuf, Managed>,
) -> Result<Step, AgentError> {
    let mut step = Step {
        skill: skill.clone(),
        agents: agents.to_vec(),
        action: Action::Install,
        modified: false,
        changes: Vec::new(),
        before: None,
        target,
    };
    if step.target.symlink_metadata().is_ok() {
        if hash_folder(&step.target).is_ok_and(|current| current == skill.hashes) {
            step.action = Action::UpToDate;
            return Ok(step);
        }
        let owner = managed.get(&step.target).filter(|m| m.source == source);
        let (Some(owner), Ok(current)) = (owner, hash_folder(&step.target)) else {
            step.action = Action::Conflict;
            return Ok(step);
        };
        step.modified = current != owner.files;
        step.action = Action::Replace;
        step.before = Some(current);
    }
    let old = step.before.clone().unwrap_or_default();
    step.changes = changes(
        &source_root.join(&skill.dir),
        &step.target,
        &old,
        &skill.hashes,
    );
    Ok(step)
}

/// Compara duas versões. Um arquivo que não der para ler aparece sem o conteúdo.
pub(crate) fn changes(
    source: &Path,
    old_root: &Path,
    old: &FileHashes,
    new: &FileHashes,
) -> Vec<FileChange> {
    let paths: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    let mut list = Vec::new();
    for path in paths {
        let status = match (old.get(path), new.get(path)) {
            (Some(a), Some(b)) if a == b => continue,
            (Some(_), Some(_)) => FileStatus::Changed,
            (None, _) => FileStatus::Added,
            (_, None) => FileStatus::Removed,
        };
        let read = |root: &Path, present: bool| {
            if present {
                fs::read(root.join(path)).ok()
            } else {
                Some(Vec::new())
            }
        };
        let before = read(old_root, status != FileStatus::Added);
        let after = read(source, status != FileStatus::Removed);
        let script = |bytes: &Option<Vec<u8>>| is_script(path, bytes.as_deref().unwrap_or(b""));
        list.push(FileChange {
            path: path.clone(),
            status,
            script: script(&after) || script(&before),
            text: before
                .zip(after)
                .and_then(|(b, a)| describe(status, &b, &a)),
        });
    }
    // Primeiro o que muda o comportamento do agente, depois os scripts.
    list.sort_by_key(|c| match c.path.as_str() {
        "SKILL.md" | ".claude-plugin/plugin.json" | "hooks/hooks.json" | ".mcp.json" => 0,
        _ if c.script => 1,
        path if path.ends_with("SKILL.md") => 2,
        _ => 3,
    });
    let mut total = 0;
    for change in &mut list {
        total += change.text.as_ref().map_or(0, String::len);
        if total > MAX_TOTAL_TEXT {
            change.text = None;
        }
    }
    list
}

fn describe(status: FileStatus, before: &[u8], after: &[u8]) -> Option<String> {
    if before.len() > MAX_TEXT || after.len() > MAX_TEXT {
        return None;
    }
    let text = |bytes| {
        std::str::from_utf8(bytes)
            .ok()
            .filter(|t| !t.contains('\0'))
    };
    let (before, after) = (text(before)?, text(after)?);
    // O Git do Windows pode ter trocado só o fim de linha; isso esconderia a mudança real.
    let (unix_before, unix_after) = (before.replace("\r\n", "\n"), after.replace("\r\n", "\n"));
    let (before, after) = if unix_before == unix_after {
        (before, after)
    } else {
        (unix_before.as_str(), unix_after.as_str())
    };
    Some(match status {
        FileStatus::Added => after.to_owned(),
        FileStatus::Removed => before.to_owned(),
        FileStatus::Changed => TextDiff::from_lines(before, after)
            .unified_diff()
            .context_radius(3)
            .to_string(),
    })
}

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::AgentError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Agent {
    ClaudeCode,
    Codex,
    OpenCode,
}

impl Agent {
    pub const ALL: [Agent; 3] = [Agent::ClaudeCode, Agent::Codex, Agent::OpenCode];

    pub(crate) fn program(self) -> Result<PathBuf, which::Error> {
        which::which(self.command())
    }

    fn command(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "claude",
            Agent::Codex => "codex",
            Agent::OpenCode => "opencode",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatus {
    pub agent: Agent,
    /// O comando está no PATH.
    pub command: bool,
    /// Há pasta de configuração. Sozinha, pode ser sobra ou outra forma de instalação.
    pub config: bool,
    pub skills_dir: PathBuf,
}

/// Onde a skill vale: para todos os projetos do usuário ou para um só.
#[derive(Debug, Clone, PartialEq)]
pub enum Scope {
    User,
    Project(PathBuf),
}

/// Pastas de configuração dos agentes no computador.
#[derive(Debug, Clone)]
pub struct AgentHome {
    home: PathBuf,
    pub(crate) claude: PathBuf,
    /// Pasta escolhida por nós: a CLI do Claude Code precisa ser avisada para não usar a real.
    pub(crate) isolated: bool,
    pub(crate) codex: PathBuf,
    opencode: PathBuf,
}

impl AgentHome {
    pub fn new(home: PathBuf) -> Self {
        Self {
            claude: home.join(".claude"),
            codex: home.join(".codex"),
            opencode: home.join(".config").join("opencode"),
            home,
            isolated: true,
        }
    }

    /// Respeita as variáveis que os próprios agentes usam para mudar de pasta.
    pub fn from_env() -> Option<Self> {
        let mut dirs = Self::new(std::env::home_dir()?);
        dirs.isolated = false;
        let var = |name| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        };
        if let Some(dir) = var("CLAUDE_CONFIG_DIR") {
            dirs.claude = dir;
        }
        if let Some(dir) = var("CODEX_HOME") {
            dirs.codex = dir;
        }
        if let Some(dir) = var("XDG_CONFIG_HOME") {
            dirs.opencode = dir.join("opencode");
        }
        Some(dirs)
    }

    pub fn detect(&self) -> Vec<AgentStatus> {
        Agent::ALL
            .into_iter()
            .map(|agent| AgentStatus {
                agent,
                command: agent.program().is_ok(),
                config: match agent {
                    Agent::ClaudeCode => &self.claude,
                    Agent::Codex => &self.codex,
                    Agent::OpenCode => &self.opencode,
                }
                .is_dir(),
                skills_dir: self.user_skills(agent),
            })
            .collect()
    }

    fn user_skills(&self, agent: Agent) -> PathBuf {
        match agent {
            Agent::ClaudeCode => self.claude.join("skills"),
            Agent::Codex => self.home.join(".agents").join("skills"),
            Agent::OpenCode => self.opencode.join("skills"),
        }
    }

    pub(crate) fn skills_dir(&self, agent: Agent, scope: &Scope) -> Result<PathBuf, AgentError> {
        let Scope::Project(project) = scope else {
            return Ok(self.user_skills(agent));
        };
        let config = match agent {
            Agent::ClaudeCode => ".claude",
            Agent::Codex => ".agents",
            Agent::OpenCode => ".opencode",
        };
        let dir = project.join(config).join("skills");
        ensure_inside(project, &dir)?;
        Ok(dir)
    }

    /// O OpenCode também lê as pastas padrão do Claude Code e do Codex.
    pub(crate) fn opencode_reads(&self, agent: Agent, scope: &Scope) -> bool {
        match (agent, scope) {
            (Agent::OpenCode, _) => false,
            (Agent::ClaudeCode, Scope::User) => self.claude == self.home.join(".claude"),
            _ => true,
        }
    }
}

/// Um repositório clonado pode trazer `.claude` como link para outra pasta do computador.
fn ensure_inside(project: &Path, dir: &Path) -> Result<(), AgentError> {
    let root = project.canonicalize()?;
    let existing = dir
        .ancestors()
        .find(|p| p.symlink_metadata().is_ok())
        .ok_or(AgentError::OutsideProject)?;
    let real = existing
        .canonicalize()
        .map_err(|_| AgentError::OutsideProject)?;
    if real.starts_with(&root) {
        Ok(())
    } else {
        Err(AgentError::OutsideProject)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_configuracao_sem_criar_nada() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join(".codex")).unwrap();
        let found = AgentHome::new(home.path().into()).detect();
        assert_eq!(
            found.iter().map(|a| a.config).collect::<Vec<_>>(),
            [false, true, false]
        );
        assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn recusa_pasta_de_projeto_que_aponta_para_fora() {
        let dir = tempfile::tempdir().unwrap();
        let (project, outside) = (dir.path().join("p"), dir.path().join("fora"));
        std::fs::create_dir(&project).unwrap();
        std::fs::create_dir(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, project.join(".claude")).unwrap();
        let home = AgentHome::new(dir.path().into());
        let result = home.skills_dir(Agent::ClaudeCode, &Scope::Project(project));
        assert!(matches!(result, Err(AgentError::OutsideProject)));
    }
}

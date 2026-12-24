//! Agentes de código e skills: detecção, leitura, planejamento e instalação.
//! Só copia arquivos. Nada do repositório é executado.

mod agent;
mod apply;
mod chat;
mod claude;
mod plan;
mod plugin;
mod process;
mod skill;
mod terminal;

use std::{io, path::Path};

pub use agent::{Agent, AgentHome, AgentStatus, Scope};
pub use apply::{Applied, apply, is_modified, move_out};
pub use chat::{Model, ask, models};
pub use claude::{ClaudeCli, InstalledPlugin, KnownMarketplace};
pub use plan::{Action, FileChange, FileStatus, InstallPlan, Managed, Step, plan};
pub use plugin::{ManagedPlugin, Marketplace, Plugin, PluginPlan, plan_plugin, scan_plugins};
use sha2::{Digest, Sha256};
pub use skill::{Skill, SkillProblem, SkillWarning, scan};
pub use terminal::open_agent;

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("duas skills selecionadas têm o mesmo nome: {0}")]
    DuplicateSkill(String),
    #[error("a skill não pode ser instalada: {0}")]
    Unsupported(String),
    #[error("os arquivos mudaram depois da revisão")]
    PlanOutdated,
    #[error("o plugin foi atualizado para uma versão mais nova que a revisada")]
    PassedReview,
    #[error("a pasta do agente aponta para fora do projeto")]
    OutsideProject,
    #[error("o Claude Code não foi encontrado")]
    ClaudeMissing,
    #[error("já existe um catálogo com esse nome: {0}")]
    MarketplaceTaken(String),
    #[error("{0}")]
    Cli(String),
    #[error("modelo inválido")]
    BadModel,
    #[error("o agente não foi encontrado")]
    AgentMissing,
    #[error("o agente demorou demais para responder")]
    TimedOut,
    #[error("cancelado")]
    Cancelled,
    #[error("{0}")]
    Failed(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// Hash de cada arquivo por caminho relativo, com `/` como separador.
pub type FileHashes = std::collections::BTreeMap<String, String>;

pub(crate) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Lista os arquivos de uma pasta. Falha se houver link simbólico, que poderia apontar para fora.
pub(crate) fn list_files(root: &Path) -> io::Result<Vec<String>> {
    fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) -> io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| io::Error::other("nome de arquivo não é UTF-8"))?;
            if prefix.is_empty() && name == ".git" {
                continue;
            }
            let path = format!("{prefix}{name}");
            if kind.is_symlink() {
                return Err(io::Error::other(format!("link simbólico: {path}")));
            } else if kind.is_dir() {
                walk(&entry.path(), &format!("{path}/"), out)?;
            } else {
                out.push(path);
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(root, "", &mut files)?;
    files.sort();
    Ok(files)
}

pub fn hash_folder(root: &Path) -> io::Result<FileHashes> {
    list_files(root)?
        .into_iter()
        .map(|file| Ok((file.clone(), hash(&std::fs::read(root.join(&file))?))))
        .collect()
}

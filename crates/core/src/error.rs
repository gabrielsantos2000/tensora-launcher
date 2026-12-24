use serde::Serialize;
use tensora_agents::AgentError;
use tensora_git::GitError;
use tensora_github::ApiError;

/// Erro com um código estável; a interface traduz a mensagem.
#[derive(Debug, PartialEq, Serialize, thiserror::Error)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AppError {
    #[error("limite da API atingido")]
    RateLimited { reset_at: Option<i64> },
    #[error("sem conexão")]
    Offline,
    #[error("busca inválida")]
    InvalidQuery,
    #[error("a pasta de destino não existe")]
    ParentMissing,
    #[error("a pasta já existe")]
    FolderExists,
    #[error("a pasta não é mais o projeto clonado")]
    FolderChanged,
    #[error("clonagem já em andamento")]
    AlreadyCloning,
    #[error("cancelado")]
    Cancelled,
    #[error("há alterações locais")]
    LocalChanges,
    #[error("o histórico local divergiu")]
    Diverged,
    #[error("nenhum editor encontrado")]
    EditorMissing,
    #[error("duas skills com o mesmo nome")]
    DuplicateSkill { name: String },
    #[error("skill não suportada")]
    SkillUnsupported { name: String },
    #[error("a skill não existe mais no repositório")]
    SkillGone,
    #[error("os arquivos mudaram depois da revisão")]
    PlanOutdated,
    #[error("o plugin passou da versão revisada")]
    PassedReview,
    #[error("a pasta aponta para fora do projeto")]
    OutsideProject,
    #[error("o Claude Code não foi encontrado")]
    ClaudeMissing,
    #[error("o agente não foi encontrado")]
    AgentMissing,
    #[error("já existe um catálogo com esse nome")]
    MarketplaceTaken { name: String },
    /// Mensagem do próprio Claude Code, sem tradução.
    #[error("{detail}")]
    ClaudeFailed { detail: String },
    #[error("o agente demorou demais")]
    AgentTimeout,
    /// O agente respondeu fora do formato pedido.
    #[error("resposta do agente não entendida")]
    AgentUnclear,
    /// Mensagem do próprio agente, sem tradução.
    #[error("{detail}")]
    AgentFailed { detail: String },
    #[error("já existe uma coleção com esse nome")]
    CollectionExists { name: String },
    #[error("login recusado")]
    LoginDenied,
    #[error("o código de login venceu")]
    LoginExpired,
    #[error("{detail}")]
    Unexpected { detail: String },
}

impl AppError {
    pub fn unexpected(error: impl std::fmt::Display) -> Self {
        Self::Unexpected {
            detail: error.to_string(),
        }
    }
}

impl From<ApiError> for AppError {
    fn from(error: ApiError) -> Self {
        match error {
            ApiError::RateLimited { reset_at } => Self::RateLimited { reset_at },
            ApiError::Offline => Self::Offline,
            ApiError::InvalidQuery => Self::InvalidQuery,
            ApiError::Unauthorized => Self::unexpected(error),
            ApiError::Unexpected(detail) => Self::Unexpected { detail },
        }
    }
}

impl From<AgentError> for AppError {
    fn from(error: AgentError) -> Self {
        match error {
            AgentError::DuplicateSkill(name) => Self::DuplicateSkill { name },
            AgentError::Unsupported(name) => Self::SkillUnsupported { name },
            AgentError::PlanOutdated => Self::PlanOutdated,
            AgentError::PassedReview => Self::PassedReview,
            AgentError::OutsideProject => Self::OutsideProject,
            AgentError::ClaudeMissing => Self::ClaudeMissing,
            AgentError::MarketplaceTaken(name) => Self::MarketplaceTaken { name },
            AgentError::Cli(detail) => Self::ClaudeFailed { detail },
            AgentError::AgentMissing => Self::AgentMissing,
            AgentError::TimedOut => Self::AgentTimeout,
            AgentError::Cancelled => Self::Cancelled,
            AgentError::Failed(detail) => Self::AgentFailed { detail },
            AgentError::BadModel | AgentError::Io(_) => Self::unexpected(error),
        }
    }
}

impl From<GitError> for AppError {
    fn from(error: GitError) -> Self {
        match error {
            GitError::FolderExists => Self::FolderExists,
            GitError::Cancelled => Self::Cancelled,
            GitError::Offline => Self::Offline,
            GitError::LocalChanges => Self::LocalChanges,
            GitError::Diverged => Self::Diverged,
            GitError::Git(_) | GitError::Io(_) => Self::unexpected(error),
        }
    }
}

impl From<tensora_storage::Error> for AppError {
    fn from(error: tensora_storage::Error) -> Self {
        Self::unexpected(error)
    }
}

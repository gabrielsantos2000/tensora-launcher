use launcher_git::GitError;
use launcher_github::ApiError;
use serde::Serialize;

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
            ApiError::Unexpected(detail) => Self::Unexpected { detail },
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

impl From<launcher_storage::Error> for AppError {
    fn from(error: launcher_storage::Error) -> Self {
        Self::unexpected(error)
    }
}

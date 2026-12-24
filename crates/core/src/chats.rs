//! Histórico do assistente. Fica só no banco deste computador.

use serde::{Deserialize, Serialize};

use crate::{Answer, AppError, Launcher};

const MAX_TITLE: usize = 80;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatView {
    pub id: i64,
    pub title: String,
    pub updated_at: i64,
}

/// Pergunta respondida, com os projetos que apareceram.
#[derive(Debug, Serialize, Deserialize)]
pub struct ChatTurn {
    pub question: String,
    pub answer: Answer,
}

impl<A> Launcher<A> {
    pub async fn chats(&self) -> Result<Vec<ChatView>, AppError> {
        let rows = self.storage.chats().await?;
        let view = |row: tensora_storage::ChatRow| ChatView {
            id: row.id,
            title: row.title,
            updated_at: row.updated_at,
        };
        Ok(rows.into_iter().map(view).collect())
    }

    pub async fn chat(&self, id: i64) -> Result<Vec<ChatTurn>, AppError> {
        let turns = self.storage.chat(id).await?;
        let turns = turns.ok_or_else(|| AppError::unexpected("conversa não encontrada"))?;
        serde_json::from_str(&turns).map_err(AppError::unexpected)
    }

    /// Sem `id`, começa uma conversa. Uma que foi apagada enquanto estava aberta volta com outro número.
    pub async fn save_chat(
        &self,
        id: Option<i64>,
        turns: &[ChatTurn],
        now: i64,
    ) -> Result<i64, AppError> {
        let first = turns
            .first()
            .ok_or_else(|| AppError::unexpected("conversa vazia"))?;
        let body = serde_json::to_string(turns).map_err(AppError::unexpected)?;
        if let Some(id) = id
            && self.storage.chat_update(id, &body, now).await?
        {
            return Ok(id);
        }
        let title: String = first.question.chars().take(MAX_TITLE).collect();
        Ok(self.storage.chat_add(&title, &body, now).await?)
    }

    pub async fn remove_chat(&self, id: Option<i64>) -> Result<(), AppError> {
        Ok(self.storage.chat_remove(id).await?)
    }
}

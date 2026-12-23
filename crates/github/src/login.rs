//! Login pelo device flow: o usuário digita um código no site do GitHub.
//! Não há segredo no app, e não pedimos nenhum escopo: só leitura de dados públicos.

use std::time::Duration;

use reqwest::{StatusCode, header};
use serde::Deserialize;
use tensora_domain::Account;

use crate::{ApiError, GithubClient};

const GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

#[derive(Clone, Deserialize)]
pub struct DeviceCode {
    device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    expires_in: u64,
    interval: u64,
}

impl DeviceCode {
    pub fn lifetime(&self) -> Duration {
        Duration::from_secs(self.expires_in)
    }

    pub fn interval(&self) -> Duration {
        Duration::from_secs(self.interval)
    }
}

#[derive(PartialEq)]
pub enum LoginPoll {
    Pending,
    /// O GitHub pediu para esperar mais entre as consultas.
    SlowDown,
    Denied,
    Expired,
    Failed(String),
    Token(String),
}

#[derive(Deserialize)]
struct TokenReply {
    access_token: Option<String>,
    error: Option<String>,
}

impl From<TokenReply> for LoginPoll {
    fn from(reply: TokenReply) -> Self {
        match (reply.access_token, reply.error.as_deref()) {
            (Some(token), _) => Self::Token(token),
            (_, Some("authorization_pending")) => Self::Pending,
            (_, Some("slow_down")) => Self::SlowDown,
            (_, Some("access_denied")) => Self::Denied,
            (_, Some("expired_token")) => Self::Expired,
            (_, error) => Self::Failed(error.unwrap_or("resposta vazia").to_owned()),
        }
    }
}

#[derive(Deserialize)]
struct ApiUser {
    login: String,
    name: Option<String>,
    avatar_url: String,
}

impl GithubClient {
    /// Esta versão do app tem cadastro no GitHub?
    pub fn can_login(&self) -> bool {
        !self.config.client_id.is_empty()
    }

    pub async fn device_code(&self) -> Result<DeviceCode, ApiError> {
        let code: DeviceCode = self
            .post(
                "/login/device/code",
                &[("client_id", &self.config.client_id)],
            )
            .await?;
        // O endereço vai para o navegador do usuário: só aceitamos o próprio GitHub.
        if !code
            .verification_uri
            .starts_with(&format!("{}/", self.config.web))
        {
            return Err(ApiError::Unexpected("endereço de login inválido".into()));
        }
        Ok(code)
    }

    pub async fn poll_login(&self, code: &DeviceCode) -> Result<LoginPoll, ApiError> {
        let form = [
            ("client_id", self.config.client_id.as_str()),
            ("device_code", &code.device_code),
            ("grant_type", GRANT),
        ];
        let reply: TokenReply = self.post("/login/oauth/access_token", &form).await?;
        Ok(reply.into())
    }

    /// Dono da autorização. Não muda a conta em uso.
    pub async fn account(&self, token: &str) -> Result<Account, ApiError> {
        let response = self
            .http
            .get(format!("{}/user", self.config.api))
            .header(header::ACCEPT, "application/vnd.github+json")
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| ApiError::Offline)?;
        let user: ApiUser = read(response).await?;
        Ok(Account {
            login: user.login,
            name: user.name,
            avatar_url: user.avatar_url,
        })
    }

    async fn post<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<T, ApiError> {
        let response = self
            .http
            .post(format!("{}{path}", self.config.web))
            .header(header::ACCEPT, "application/json")
            .form(form)
            .send()
            .await
            .map_err(|_| ApiError::Offline)?;
        read(response).await
    }
}

/// Os erros não incluem o corpo da resposta, que pode ter a autorização.
async fn read<T: serde::de::DeserializeOwned>(response: reqwest::Response) -> Result<T, ApiError> {
    if response.status() != StatusCode::OK {
        return Err(ApiError::Unexpected(response.status().to_string()));
    }
    response
        .json()
        .await
        .map_err(|_| ApiError::Unexpected("resposta de login inválida".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entende_as_respostas_do_login() {
        let poll = |json: &str| LoginPoll::from(serde_json::from_str::<TokenReply>(json).unwrap());
        assert!(poll(r#"{"access_token":"x","scope":""}"#) == LoginPoll::Token("x".into()));
        assert!(poll(r#"{"error":"authorization_pending"}"#) == LoginPoll::Pending);
        assert!(poll(r#"{"error":"slow_down","interval":10}"#) == LoginPoll::SlowDown);
        assert!(poll(r#"{"error":"access_denied"}"#) == LoginPoll::Denied);
        assert!(poll(r#"{"error":"expired_token"}"#) == LoginPoll::Expired);
        assert!(
            poll(r#"{"error":"device_flow_disabled"}"#)
                == LoginPoll::Failed("device_flow_disabled".into())
        );
    }
}

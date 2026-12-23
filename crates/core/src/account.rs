//! Conta do GitHub, opcional. A autorização fica no cofre do sistema, nunca no banco.

use std::{
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use keyring::{Entry, Error as KeyringError};
use serde::Serialize;
use tensora_domain::{Account, Profile, Repo, split_full_name};
use tensora_github::{ApiError, DeviceCode, GithubClient, LoginPoll};

use crate::{AppError, FRESH_SECONDS, Launcher, PAGE_FRESH_SECONDS, library::blocking};

const ACCOUNT_KEY: &str = "github_account";
const SLOW_DOWN: Duration = Duration::from_secs(5);
/// De quanto em quanto tempo a espera percebe um cancelamento.
const TICK: Duration = Duration::from_millis(200);

#[derive(Debug, Serialize)]
pub struct AccountView {
    /// `false` quando esta versão do app não tem cadastro no GitHub.
    pub available: bool,
    pub account: Option<Account>,
}

/// O que o usuário precisa para autorizar no site.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginCode {
    pub user_code: String,
    pub verification_uri: String,
}

/// Só um login por vez: começar outro ou cancelar encerra o anterior.
#[derive(Default)]
pub(crate) struct PendingLogin {
    next: AtomicU64,
    code: Mutex<Option<(u64, DeviceCode)>>,
}

impl PendingLogin {
    fn current(&self) -> Option<(u64, DeviceCode)> {
        self.code.lock().unwrap().clone()
    }

    fn is_current(&self, id: u64) -> bool {
        matches!(&*self.code.lock().unwrap(), Some((current, _)) if *current == id)
    }

    fn end(&self, id: u64) {
        self.code
            .lock()
            .unwrap()
            .take_if(|(current, _)| *current == id);
    }
}

impl Launcher<GithubClient> {
    /// Reativa a conta da última sessão. Sem cofre, o app segue sem conta.
    pub async fn restore_account(&self) {
        if let Ok(Some(token)) = self.vault(|entry| entry.get_password()).await {
            self.api.set_token(Some(token));
        }
    }

    pub async fn account(&self) -> Result<AccountView, AppError> {
        // O GitHub recusou a autorização: foi revogada ou venceu.
        if self.api.token_rejected() {
            self.logout().await?;
        }
        let account = match self.api.signed_in() {
            true => self.storage.setting(ACCOUNT_KEY).await?,
            false => None,
        };
        Ok(AccountView {
            available: self.api.can_login(),
            account: account.and_then(|json| serde_json::from_str(&json).ok()),
        })
    }

    pub async fn profile(&self, now: i64) -> Result<Profile, AppError> {
        let login = self.account().await?.account.map(|a| a.login);
        let login = login.ok_or_else(|| AppError::unexpected("sem conta conectada"))?;
        let cached = self
            .cached(&format!("profile:{login}"), FRESH_SECONDS, now, |_| {
                self.api.profile(&login)
            })
            .await?;
        Ok(cached.value)
    }

    /// Um repositório pelo nome, para abrir a página a partir da biblioteca.
    pub async fn repo(&self, full_name: &str, now: i64) -> Result<Repo, AppError> {
        split_full_name(full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        let key = format!("repo:{full_name}");
        let cached = self
            .cached(&key, PAGE_FRESH_SECONDS, now, |_| self.api.repo(full_name))
            .await?;
        Ok(cached.value)
    }

    pub async fn start_login(&self) -> Result<LoginCode, AppError> {
        let code = self.api.device_code().await?;
        let view = LoginCode {
            user_code: code.user_code.clone(),
            verification_uri: code.verification_uri.clone(),
        };
        let id = self.login.next.fetch_add(1, Ordering::Relaxed);
        *self.login.code.lock().unwrap() = Some((id, code));
        Ok(view)
    }

    /// Espera o usuário autorizar no site.
    pub async fn finish_login(&self) -> Result<Account, AppError> {
        let (id, code) = self.login.current().ok_or(AppError::Cancelled)?;
        let result = self.wait_login(id, &code).await;
        self.login.end(id);
        result
    }

    pub fn cancel_login(&self) {
        *self.login.code.lock().unwrap() = None;
    }

    async fn wait_login(&self, id: u64, code: &DeviceCode) -> Result<Account, AppError> {
        let deadline = Instant::now() + code.lifetime();
        let mut interval = code.interval();
        let token = loop {
            let next = Instant::now() + interval;
            while Instant::now() < next {
                tokio::time::sleep(TICK).await;
                if !self.login.is_current(id) {
                    return Err(AppError::Cancelled);
                }
            }
            if Instant::now() >= deadline {
                return Err(AppError::LoginExpired);
            }
            match self.api.poll_login(code).await {
                // Uma queda de internet não precisa invalidar o código.
                Ok(LoginPoll::Pending) | Err(ApiError::Offline) => {}
                Ok(LoginPoll::SlowDown) => interval += SLOW_DOWN,
                Ok(LoginPoll::Denied) => return Err(AppError::LoginDenied),
                Ok(LoginPoll::Expired) => return Err(AppError::LoginExpired),
                Ok(LoginPoll::Failed(detail)) => return Err(AppError::unexpected(detail)),
                Ok(LoginPoll::Token(token)) => break token,
                Err(error) => return Err(error.into()),
            }
        };

        let account = self.api.account(&token).await?;
        if !self.login.is_current(id) {
            return Err(AppError::Cancelled);
        }
        let json = serde_json::to_string(&account).map_err(AppError::unexpected)?;
        self.storage.setting_put(ACCOUNT_KEY, &json).await?;
        let secret = token.clone();
        self.vault(move |entry| entry.set_password(&secret)).await?;
        self.api.set_token(Some(token));
        Ok(account)
    }

    /// Esquece a conta neste computador. Revogar de vez é no site do GitHub.
    pub async fn logout(&self) -> Result<(), AppError> {
        self.vault(|entry| entry.delete_credential()).await?;
        self.api.set_token(None);
        Ok(self.storage.setting_put(ACCOUNT_KEY, "").await?)
    }

    /// `None` quando não há nada guardado.
    async fn vault<T: Send + 'static>(
        &self,
        action: impl FnOnce(&Entry) -> Result<T, KeyringError> + Send + 'static,
    ) -> Result<Option<T>, AppError> {
        let service = self.paths.secrets.clone();
        blocking(move || {
            let entry = Entry::new(&service, "github").map_err(AppError::unexpected)?;
            match action(&entry) {
                Ok(value) => Ok(Some(value)),
                Err(KeyringError::NoEntry) => Ok(None),
                Err(error) => Err(AppError::unexpected(error)),
            }
        })
        .await
    }
}

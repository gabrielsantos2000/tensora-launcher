//! Plugins do Claude Code pela CLI oficial. Só usa saídas em JSON.

use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{Action, Agent, AgentError, AgentHome, PluginPlan, Scope};

/// A própria CLI desiste de clonar depois de 2 minutos.
const TIMEOUT: Duration = Duration::from_secs(180);

pub struct ClaudeCli {
    program: PathBuf,
    config: PathBuf,
    isolated: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPlugin {
    pub id: String,
    #[serde(default)]
    pub version: Option<String>,
    pub scope: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub install_path: Option<PathBuf>,
    #[serde(default)]
    pub project_path: Option<PathBuf>,
}

impl InstalledPlugin {
    pub fn is(&self, id: &str, scope: &Scope) -> bool {
        self.id == id
            && match scope {
                Scope::User => self.scope == "user",
                Scope::Project(project) => {
                    self.scope == "project"
                        && self
                            .project_path
                            .as_deref()
                            .is_some_and(|p| same_path(p, project))
                }
            }
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownMarketplace {
    name: String,
    #[serde(default)]
    repo: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    install_location: Option<PathBuf>,
}

impl KnownMarketplace {
    fn comes_from(&self, source: &str) -> bool {
        let repo = self.repo.as_deref().or_else(|| {
            let url = self.url.as_deref()?;
            let path = url
                .strip_prefix("https://github.com/")
                .or_else(|| url.strip_prefix("git@github.com:"))?;
            Some(path.trim_end_matches('/').trim_end_matches(".git"))
        });
        repo.is_some_and(|r| r.eq_ignore_ascii_case(source))
    }
}

/// O catálogo já está cadastrado? Erro se o nome pertence a outro repositório.
pub(crate) fn is_known(
    list: &[KnownMarketplace],
    name: &str,
    source: &str,
) -> Result<bool, AgentError> {
    match list.iter().find(|m| m.name == name) {
        None => Ok(false),
        Some(m) if m.comes_from(source) => Ok(true),
        Some(_) => Err(AgentError::MarketplaceTaken(name.to_owned())),
    }
}

impl ClaudeCli {
    pub fn find(home: &AgentHome) -> Result<Self, AgentError> {
        let program = Agent::ClaudeCode
            .program()
            .map_err(|_| AgentError::ClaudeMissing)?;
        Ok(Self {
            program,
            config: home.claude.clone(),
            isolated: home.isolated,
        })
    }

    /// Plugins vistos de um alcance. Só dentro do projeto a CLI informa se um plugin dele está ativo.
    pub fn plugins(&self, scope: &Scope) -> Result<Vec<InstalledPlugin>, AgentError> {
        self.list(&["plugin", "list", "--json"], folder(scope))
    }

    pub fn marketplaces(&self) -> Result<Vec<KnownMarketplace>, AgentError> {
        self.list(&["plugin", "marketplace", "list", "--json"], None)
    }

    fn list<T: DeserializeOwned>(
        &self,
        args: &[&str],
        dir: Option<&Path>,
    ) -> Result<T, AgentError> {
        let output = self.run(args, dir)?;
        if !output.ok {
            return Err(output.error());
        }
        serde_json::from_str(&output.stdout).map_err(|e| AgentError::Cli(e.to_string()))
    }

    /// Executa um comando que responde com uma linha JSON e exige `outcome: ok`.
    fn change(&self, args: &[String], scope: &Scope) -> Result<(), AgentError> {
        let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
        args.push("--json");
        let output = self.run(&args, folder(scope))?;
        let outcome = output
            .answer()
            .and_then(|a| Some(a.get("outcome")?.as_str()? == "ok"));
        if output.ok && outcome == Some(true) {
            Ok(())
        } else {
            Err(output.error())
        }
    }

    /// Instala ou atualiza exatamente o commit revisado. `head` lê o commit de um clone.
    pub fn apply(
        &self,
        plan: &PluginPlan,
        commit: &str,
        head: impl Fn(&Path) -> Option<String>,
    ) -> Result<(), AgentError> {
        if !matches!(plan.step.action, Action::Install | Action::Replace) {
            return Ok(());
        }
        let known = is_known(&self.marketplaces()?, &plan.marketplace, &plan.source)?;
        if known != plan.marketplace_known {
            return Err(AgentError::PlanOutdated);
        }
        let [catalog, plugin] = &plan.commands;
        self.change(catalog, &Scope::User)?;

        // A CLI baixa sozinha a versão mais nova: ela precisa ser a que o usuário revisou.
        let is_reviewed = || -> Result<bool, AgentError> {
            let list = self.marketplaces()?;
            let ready = is_known(&list, &plan.marketplace, &plan.source)?;
            let clone = list.into_iter().find(|m| m.name == plan.marketplace);
            let current = clone.and_then(|m| head(&m.install_location?));
            Ok(ready && current.as_deref() == Some(commit))
        };
        let install = || {
            if !is_reviewed()? {
                return Err(AgentError::PlanOutdated);
            }
            self.change(plugin, &plan.scope)?;
            // O próprio comando pode ter atualizado o catálogo entre a conferência e a cópia.
            if is_reviewed()? {
                return Ok(());
            }
            if plan.step.action == Action::Replace {
                return Err(AgentError::PassedReview);
            }
            self.uninstall(&plan.id, &plan.scope)?;
            Err(AgentError::PlanOutdated)
        };
        let result = install();
        if result.is_err() && !known {
            // Só desfaz o cadastro feito agora; um que já existia pode ter outros plugins.
            let args = [
                "plugin",
                "marketplace",
                "remove",
                &plan.marketplace,
                "--scope",
                "user",
            ];
            let _ = self.change(&args.map(str::to_owned), &Scope::User);
        }
        result
    }

    pub fn uninstall(&self, id: &str, scope: &Scope) -> Result<(), AgentError> {
        if !self.plugins(scope)?.iter().any(|p| p.is(id, scope)) {
            return Ok(());
        }
        let args = ["plugin", "uninstall", id, "--scope", scope_name(scope)];
        self.change(&args.map(str::to_owned), scope)
    }

    fn run(&self, args: &[&str], dir: Option<&Path>) -> Result<Output, AgentError> {
        let mut command = Command::new(&self.program);
        command
            .args(args)
            // Fora de um projeto, usa uma pasta neutra em vez da pasta de onde o app foi aberto.
            .current_dir(dir.map_or_else(std::env::temp_dir, Path::to_path_buf))
            // Sem janela para responder, um pedido de senha travaria o comando.
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GCM_INTERACTIVE", "never")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if self.isolated {
            command.env("CLAUDE_CONFIG_DIR", &self.config);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn()?;
        let stdout = read_all(child.stdout.take());
        let stderr = read_all(child.stderr.take());
        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if start.elapsed() > TIMEOUT {
                let _ = child.kill();
                let _ = child.wait();
                return Err(AgentError::Cli(
                    "o Claude Code demorou demais para responder".into(),
                ));
            }
            thread::sleep(Duration::from_millis(30));
        };
        // Um processo filho esquecido pode segurar a saída aberta; não esperamos por ele.
        let text =
            |r: mpsc::Receiver<String>| r.recv_timeout(Duration::from_secs(5)).unwrap_or_default();
        Ok(Output {
            ok: status.success(),
            stdout: text(stdout),
            stderr: text(stderr),
        })
    }
}

fn folder(scope: &Scope) -> Option<&Path> {
    match scope {
        Scope::User => None,
        Scope::Project(path) => Some(path),
    }
}

pub(crate) fn scope_name(scope: &Scope) -> &'static str {
    match scope {
        Scope::User => "user",
        Scope::Project(_) => "project",
    }
}

fn read_all(pipe: Option<impl Read + Send + 'static>) -> mpsc::Receiver<String> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        let _ = send.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    receive
}

struct Output {
    ok: bool,
    stdout: String,
    stderr: String,
}

impl Output {
    fn answer(&self) -> Option<Value> {
        serde_json::from_str(self.stdout.lines().rfind(|l| !l.trim().is_empty())?).ok()
    }

    /// A mensagem do Claude Code, como veio.
    fn error(&self) -> AgentError {
        let message = self
            .answer()
            .and_then(|a| Some(a.get("message")?.as_str()?.to_owned()));
        AgentError::Cli(message.unwrap_or_else(|| self.stderr.trim().to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconhece_a_origem_do_catalogo() {
        let list: Vec<KnownMarketplace> = serde_json::from_str(
            r#"[{"name":"a","source":"github","repo":"X/y","installLocation":"C:\\a"},
                {"name":"b","source":"git","url":"https://github.com/x/y.git"},
                {"name":"c","source":"directory","path":"/tmp"}]"#,
        )
        .unwrap();
        assert!(is_known(&list, "a", "x/y").unwrap());
        assert!(is_known(&list, "b", "x/y").unwrap());
        assert!(!is_known(&list, "novo", "x/y").unwrap());
        assert!(matches!(
            is_known(&list, "a", "z/y"),
            Err(AgentError::MarketplaceTaken(_))
        ));
        assert!(matches!(
            is_known(&list, "c", "x/y"),
            Err(AgentError::MarketplaceTaken(_))
        ));
    }

    #[test]
    fn usa_a_mensagem_do_claude() {
        let output = |stdout: &str| Output {
            ok: false,
            stdout: stdout.into(),
            stderr: "erro cru\n".into(),
        };
        let json = "aviso\n{\"outcome\":\"failed\",\"message\":\"não achei\"}\n";
        assert_eq!(output(json).error().to_string(), "não achei");
        assert_eq!(output("").error().to_string(), "erro cru");
    }
}

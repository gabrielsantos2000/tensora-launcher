use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;
use serde_json::Value;

use crate::{
    Action, Agent, AgentError, FileHashes, InstalledPlugin, Scope, Skill, SkillProblem,
    SkillWarning, Step,
    claude::{KnownMarketplace, is_known, scope_name},
    hash, list_files,
    plan::changes,
    skill::{is_script, split_header, text_warnings},
};

const MAX_FILES: usize = 2000;
const MAX_BYTES: u64 = 50 * 1024 * 1024;

/// Catálogo de plugins do Claude Code dentro de um repositório.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Marketplace {
    pub name: String,
    pub plugins: Vec<Plugin>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plugin {
    /// Mesmos dados de uma skill: nome, arquivos, avisos e impedimento.
    #[serde(flatten)]
    pub item: Skill,
    pub version: Option<String>,
    /// Pastas das skills ativadas, quando o catálogo escolhe só algumas do repositório.
    pub active: Vec<String>,
}

/// O que o Tensora sabe de um plugin que ele instalou.
pub struct ManagedPlugin {
    pub commit: String,
    pub files: FileHashes,
}

#[derive(Debug, Clone)]
pub struct PluginPlan {
    pub id: String,
    pub source: String,
    pub marketplace: String,
    pub marketplace_known: bool,
    pub scope: Scope,
    /// Argumentos do `claude`: primeiro o catálogo, depois o plugin.
    pub commands: [Vec<String>; 2],
    pub step: Step,
    /// Arquivos que ficam instalados depois do plano.
    pub files: FileHashes,
}

/// `None` se o repositório não tem um catálogo legível.
pub fn scan_plugins(root: &Path) -> Option<Marketplace> {
    let file = root.join(".claude-plugin").join("marketplace.json");
    let file: Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    let name = file
        .get("name")?
        .as_str()
        .filter(|n| valid_id(n))?
        .to_owned();
    let base = file.pointer("/metadata/pluginRoot").and_then(Value::as_str);
    let plugins = file.get("plugins")?.as_array()?;
    let plugins = plugins
        .iter()
        .filter_map(|entry| read(root, base, entry))
        .collect();
    Some(Marketplace { name, plugins })
}

/// Letras, números, `.`, `_` e `-`, sem começar por símbolo: nunca vira uma opção da CLI.
fn valid_id(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

fn read(root: &Path, base: Option<&str>, entry: &Value) -> Option<Plugin> {
    let name = entry.get("name")?.as_str().filter(|n| valid_id(n))?;
    let text = |value: &Value, key: &str| value.get(key)?.as_str().map(|t| t.trim().to_owned());
    let mut plugin = Plugin {
        item: Skill {
            dir: String::new(),
            name: name.to_owned(),
            description: text(entry, "description").unwrap_or_default(),
            files: 0,
            bytes: 0,
            warnings: Vec::new(),
            problem: None,
            hashes: FileHashes::new(),
        },
        version: text(entry, "version"),
        active: Vec::new(),
    };
    if let Err(problem) = inspect(root, base, entry, &mut plugin) {
        plugin.item.problem = Some(problem);
    }
    Some(plugin)
}

fn inspect(
    root: &Path,
    base: Option<&str>,
    entry: &Value,
    plugin: &mut Plugin,
) -> Result<(), SkillProblem> {
    // Só o que está neste repositório pode ser revisado antes de instalar.
    let source = entry
        .get("source")
        .and_then(Value::as_str)
        .ok_or(SkillProblem::ExternalSource)?;
    let dir = relative_dir(source, base).ok_or(SkillProblem::InvalidPlugin)?;
    let folder = root.join(&dir);
    let inside = matches!((folder.canonicalize(), root.canonicalize()),
        (Ok(folder), Ok(root)) if folder.is_dir() && folder.starts_with(&root));
    if !inside {
        return Err(SkillProblem::InvalidPlugin);
    }
    let item = &mut plugin.item;
    item.dir = dir;

    let manifest = match fs::read(folder.join(".claude-plugin").join("plugin.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| SkillProblem::InvalidPlugin)?,
        Err(_) => Value::Null,
    };
    let text = |key: &str| manifest.get(key)?.as_str().map(|t| t.trim().to_owned());
    if item.description.is_empty() {
        item.description = text("description").unwrap_or_default();
    }
    plugin.version = text("version").or(plugin.version.take());
    let declares = |key: &str| {
        [&manifest, entry].into_iter().any(|v| match v.get(key) {
            None | Some(Value::Null) => false,
            Some(Value::Array(list)) => !list.is_empty(),
            Some(Value::Object(map)) => !map.is_empty(),
            Some(_) => true,
        })
    };
    if manifest.is_null()
        && let Some(list) = entry.get("skills").and_then(Value::as_array)
    {
        let dirs = list
            .iter()
            .filter_map(Value::as_str)
            .map(|s| relative_dir(s, None));
        plugin.active = dirs
            .collect::<Option<_>>()
            .ok_or(SkillProblem::InvalidPlugin)?;
    }
    let active = &plugin.active;
    // Dependências seriam instaladas junto, sem passar pela revisão.
    if declares("dependencies") {
        return Err(SkillProblem::Dependencies);
    }

    let files = list_files(&folder).map_err(|_| SkillProblem::UnsafeFiles)?;
    item.files = files.len();
    item.bytes = files
        .iter()
        .filter_map(|f| folder.join(f).metadata().ok())
        .map(|m| m.len())
        .sum();
    if item.files > MAX_FILES || item.bytes > MAX_BYTES {
        return Err(SkillProblem::TooLarge);
    }

    let has = |file: &str| files.iter().any(|f| f == file);
    let custom_paths = ["commands", "agents"].into_iter().any(declares)
        || (declares("skills") && active.is_empty());
    let hooks = declares("hooks") || has("hooks/hooks.json");
    let servers = ["mcpServers", "lspServers", "monitors"]
        .into_iter()
        .any(declares)
        || manifest.pointer("/experimental/monitors").is_some()
        || [".mcp.json", ".lsp.json", "monitors/monitors.json"]
            .into_iter()
            .any(has);
    let executables = files.iter().any(|f| f.starts_with("bin/"));
    let locks = [
        "package-lock.json",
        "npm-shrinkwrap.json",
        "yarn.lock",
        "pnpm-lock.yaml",
        "bun.lock",
        "bun.lockb",
    ];
    let packages = has("package.json") && locks.into_iter().any(has);

    let (mut scripts, mut found) = (0, Vec::new());
    for file in &files {
        let bytes = fs::read(folder.join(file)).map_err(|_| SkillProblem::UnsafeFiles)?;
        scripts += usize::from(is_script(file, &bytes));
        let read_by_agent = custom_paths
            || is_active(active, file)
            || (active.is_empty() && file.ends_with("SKILL.md"))
            || file.starts_with("commands/")
            || file.starts_with("agents/");
        if file.ends_with(".md") && read_by_agent {
            let text = String::from_utf8_lossy(&bytes);
            let (header, body) = split_header(&text).unwrap_or((Default::default(), &text));
            found.extend(text_warnings(&header, body));
        }
        item.hashes.insert(file.clone(), hash(&bytes));
    }

    let warnings = &mut item.warnings;
    if hooks || found.contains(&SkillWarning::Hooks) {
        warnings.push(SkillWarning::Hooks);
    }
    if servers {
        warnings.push(SkillWarning::Servers);
    }
    if executables {
        warnings.push(SkillWarning::Executables);
    }
    if packages {
        warnings.push(SkillWarning::NodePackages);
    }
    if scripts > 0 {
        warnings.push(SkillWarning::Scripts { count: scripts });
    }
    let mut tools: Vec<String> = Vec::new();
    for warning in &found {
        if let SkillWarning::AllowedTools { tools: list } = warning
            && !tools.contains(list)
        {
            tools.push(list.clone());
        }
    }
    if !tools.is_empty() {
        warnings.push(SkillWarning::AllowedTools {
            tools: tools.join(", "),
        });
    }
    if found.contains(&SkillWarning::InlineCommands) {
        warnings.push(SkillWarning::InlineCommands);
    }
    Ok(())
}

fn is_active(active: &[String], file: &str) -> bool {
    active.iter().any(|dir| {
        dir.is_empty()
            || file
                .strip_prefix(dir.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// Pasta do plugin com `/`, ou `None` se sair do repositório.
fn relative_dir(source: &str, base: Option<&str>) -> Option<String> {
    let clean = |path: &str| {
        let parts: Vec<&str> = path
            .split('/')
            .filter(|p| !p.is_empty() && *p != ".")
            .collect();
        let safe = !path.starts_with('/') && !path.contains(['\\', ':']) && !parts.contains(&"..");
        safe.then(|| parts.join("/"))
    };
    if source == "." || source.starts_with("./") {
        return clean(source);
    }
    if source.is_empty() || source.contains('/') {
        return None;
    }
    clean(&format!("{}/{source}", clean(base?)?))
}

/// Monta o plano de instalação ou atualização, sem alterar nada.
#[allow(clippy::too_many_arguments)]
pub fn plan_plugin(
    root: &Path,
    source: &str,
    commit: &str,
    marketplace: &str,
    plugin: &Plugin,
    scope: &Scope,
    known: &[KnownMarketplace],
    installed: &[InstalledPlugin],
    managed: Option<&ManagedPlugin>,
) -> Result<PluginPlan, AgentError> {
    let item = &plugin.item;
    if item.problem.is_some() {
        return Err(AgentError::Unsupported(item.name.clone()));
    }
    let marketplace_known = is_known(known, marketplace, source)?;
    let id = format!("{}@{marketplace}", item.name);
    let current = installed.iter().find(|p| p.is(&id, scope));

    // Com versão declarada, o Claude Code só troca os arquivos quando ela muda.
    let same_version = |p: &InstalledPlugin| {
        plugin.version.is_some() && plugin.version.as_deref() == p.version.as_deref()
    };
    let (action, verb) = match (current, managed) {
        (None, _) => (Action::Install, "install"),
        (Some(_), None) => (Action::Conflict, "install"),
        (Some(p), Some(m)) if m.commit == commit || same_version(p) => (Action::UpToDate, "update"),
        (Some(_), Some(_)) => (Action::Replace, "update"),
    };

    let empty = (PathBuf::new(), FileHashes::new());
    let (old_root, old) = match (action, current, managed) {
        (Action::Replace, Some(p), Some(m)) => {
            (p.install_path.clone().unwrap_or_default(), m.files.clone())
        }
        _ => empty,
    };
    let mut list = match action {
        Action::Install | Action::Replace => {
            changes(&root.join(&item.dir), &old_root, &old, &item.hashes)
        }
        _ => Vec::new(),
    };
    // O que o agente vai ler vem antes do que só é copiado junto.
    list.sort_by_key(|c| !is_active(&plugin.active, &c.path));
    let files = match (action, managed) {
        (Action::UpToDate, Some(m)) => m.files.clone(),
        _ => item.hashes.clone(),
    };
    let args = |list: &[&str]| list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    let catalog = if marketplace_known {
        args(&["plugin", "marketplace", "update", marketplace])
    } else {
        args(&["plugin", "marketplace", "add", source, "--scope", "user"])
    };
    Ok(PluginPlan {
        commands: [
            catalog,
            args(&["plugin", verb, &id, "--scope", scope_name(scope)]),
        ],
        source: source.to_owned(),
        marketplace: marketplace.to_owned(),
        marketplace_known,
        scope: scope.clone(),
        files,
        step: Step {
            skill: item.clone(),
            agents: vec![Agent::ClaudeCode],
            target: PathBuf::from(&id),
            action,
            modified: false,
            changes: list,
            before: None,
        },
        id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skill::tests::{skill_text, write};

    fn repo(plugins: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let text = format!(
            r#"{{"name":"loja","metadata":{{"pluginRoot":"./plugins"}},"plugins":[{plugins}]}}"#
        );
        write(dir.path(), ".claude-plugin/marketplace.json", &text);
        dir
    }

    #[test]
    fn le_plugin_e_mostra_o_que_ele_pode_executar() {
        let dir = repo(
            r#"{"name":"a","source":"./plugins/a"},{"name":"b","source":"b","mcpServers":{"x":{}}}"#,
        );
        write(
            dir.path(),
            "plugins/a/.claude-plugin/plugin.json",
            r#"{"version":"1.0","description":"Oi"}"#,
        );
        write(dir.path(), "plugins/a/hooks/hooks.json", "{}");
        write(dir.path(), "plugins/a/bin/x", "#!/bin/sh");
        write(
            dir.path(),
            "plugins/a/commands/c.md",
            "Estado: !`git status`",
        );
        write(dir.path(), "plugins/a/README.md", "exemplo !`x`");
        write(dir.path(), "plugins/b/skills/s/SKILL.md", &skill_text("s"));
        let found = scan_plugins(dir.path()).unwrap();
        assert_eq!(found.name, "loja");
        let [a, b] = &found.plugins[..] else { panic!() };
        assert_eq!(
            (a.version.as_deref(), a.item.description.as_str()),
            (Some("1.0"), "Oi")
        );
        assert_eq!(
            a.item.warnings,
            [
                SkillWarning::Hooks,
                SkillWarning::Executables,
                SkillWarning::Scripts { count: 1 },
                SkillWarning::InlineCommands,
            ]
        );
        assert_eq!((b.item.dir.as_str(), b.item.problem), ("plugins/b", None));
        assert_eq!(b.item.warnings, [SkillWarning::Servers]);
    }

    #[test]
    fn separa_o_ativo_do_que_so_e_copiado() {
        let dir = repo(r#"{"name":"a","source":"./","strict":false,"skills":["./skills/a"]}"#);
        write(dir.path(), "skills/a/SKILL.md", &skill_text("a"));
        write(dir.path(), "skills/ab/SKILL.md", "---\nname: ab\n---\n!`x`");
        write(dir.path(), "skills/ab/x.sh", "");
        let plugin = scan_plugins(dir.path()).unwrap().plugins.remove(0);
        assert_eq!(plugin.active, ["skills/a"]);
        assert_eq!(plugin.item.warnings, [SkillWarning::Scripts { count: 1 }]);
        let plan = plan_plugin(
            dir.path(),
            "x/y",
            "c",
            "loja",
            &plugin,
            &Scope::User,
            &[],
            &[],
            None,
        );
        assert_eq!(plan.unwrap().step.changes[0].path, "skills/a/SKILL.md");
    }

    #[test]
    fn recusa_o_que_nao_da_para_revisar() {
        let dir = repo(
            r#"{"name":"a","source":{"source":"npm","package":"x"}},{"name":"b","source":"./../fora"},
               {"name":"c","source":"./nada"},{"name":"d","source":"./","dependencies":["x"]},
               {"name":"--scope","source":"./"},{"name":"e","source":"C:/x"}"#,
        );
        let found = scan_plugins(dir.path()).unwrap().plugins;
        let problems: Vec<_> = found.iter().map(|p| p.item.problem.unwrap()).collect();
        use SkillProblem::*;
        assert_eq!(
            problems,
            [
                ExternalSource,
                InvalidPlugin,
                InvalidPlugin,
                Dependencies,
                InvalidPlugin
            ]
        );
    }

    #[test]
    fn plano_respeita_o_que_ja_existe() {
        let dir = repo(r#"{"name":"a","source":"./p"}"#);
        write(dir.path(), "p/x.md", "novo\n");
        write(dir.path(), "velho/x.md", "antigo\r\n");
        let market = scan_plugins(dir.path()).unwrap();
        let installed = |version: &str| {
            vec![InstalledPlugin {
                id: "a@loja".into(),
                version: Some(version.into()),
                scope: "user".into(),
                enabled: true,
                install_path: Some(dir.path().join("velho")),
                project_path: None,
            }]
        };
        let old = ManagedPlugin {
            commit: "c1".into(),
            files: [("x.md".to_owned(), "h".to_owned())].into(),
        };
        let mut plugin = market.plugins[0].clone();
        let plan = |plugin: &Plugin, installed: &[InstalledPlugin], managed| {
            plan_plugin(
                dir.path(),
                "x/y",
                "c2",
                "loja",
                plugin,
                &Scope::User,
                &[],
                installed,
                managed,
            )
            .unwrap()
        };
        let new = plan(&plugin, &[], None);
        assert_eq!(new.step.action, Action::Install);
        assert_eq!(
            new.commands[0].join(" "),
            "plugin marketplace add x/y --scope user"
        );
        assert_eq!(
            new.commands[1].join(" "),
            "plugin install a@loja --scope user"
        );
        assert_eq!(
            plan(&plugin, &installed("1"), None).step.action,
            Action::Conflict
        );

        let update = plan(&plugin, &installed("1"), Some(&old));
        assert_eq!(update.step.action, Action::Replace);
        assert!(
            update.step.changes[0]
                .text
                .as_ref()
                .unwrap()
                .contains("-antigo\n+novo")
        );

        // Mesma versão declarada: o Claude Code não troca nada, então não prometemos mudança.
        plugin.version = Some("1".into());
        let same = plan(&plugin, &installed("1"), Some(&old));
        assert_eq!(
            (same.step.action, same.files),
            (Action::UpToDate, old.files.clone())
        );
    }
}

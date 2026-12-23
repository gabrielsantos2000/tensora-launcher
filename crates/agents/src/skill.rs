use std::{collections::HashSet, fs, io, path::Path};

use serde::Serialize;
use serde_yaml_ng::{Mapping, Value};

use crate::{FileHashes, hash, list_files};

const MAX_FILES: usize = 500;
const MAX_BYTES: u64 = 20 * 1024 * 1024;
const SCRIPTS: [&str; 24] = [
    "bash", "bat", "cjs", "cmd", "dll", "dylib", "exe", "fish", "jar", "js", "lua", "mjs", "php",
    "pl", "ps1", "psm1", "py", "rb", "sh", "so", "ts", "vbs", "wasm", "zsh",
];

/// Motivo para não oferecer a instalação.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SkillProblem {
    /// Sem `name` e `description` legíveis no início do SKILL.md.
    InvalidHeader,
    /// O nome vira nome de pasta e precisa seguir o formato aceito pelos três agentes.
    InvalidName,
    TooLarge,
    /// Links simbólicos ou arquivos ilegíveis.
    UnsafeFiles,
    /// O plugin fica em outro lugar e não pode ser revisado aqui.
    ExternalSource,
    /// O plugin instalaria outros plugins junto.
    Dependencies,
    /// Pasta ou plugin.json inválido.
    InvalidPlugin,
}

/// Algo que o usuário deve olhar antes de instalar. Não significa que seja malicioso.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SkillWarning {
    Scripts {
        count: usize,
    },
    /// Comandos executados sozinhos em certos eventos do agente.
    Hooks,
    /// Ferramentas liberadas sem pedir permissão.
    AllowedTools {
        tools: String,
    },
    /// Comandos embutidos no texto, executados quando a skill é carregada.
    InlineCommands,
    /// Programas que o agente inicia sozinho, como servidores MCP.
    Servers,
    /// Executáveis que passam a ficar disponíveis para o agente.
    Executables,
    /// Pacotes do npm instalados junto.
    NodePackages,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skill {
    /// Pasta dentro do repositório, com `/`. Vazia quando a skill é o repositório todo.
    pub dir: String,
    pub name: String,
    pub description: String,
    pub files: usize,
    pub bytes: u64,
    pub warnings: Vec<SkillWarning>,
    pub problem: Option<SkillProblem>,
    #[serde(skip)]
    pub hashes: FileHashes,
}

/// Encontra as skills de um repositório. Cópias idênticas aparecem uma vez só.
pub fn scan(root: &Path) -> io::Result<Vec<Skill>> {
    let mut dirs = Vec::new();
    find(root, "", &mut dirs)?;
    dirs.sort();
    let mut seen = HashSet::new();
    Ok(dirs
        .into_iter()
        .map(|dir| read(root, dir))
        .filter(|s| s.hashes.is_empty() || seen.insert(s.hashes.clone()))
        .collect())
}

fn find(root: &Path, dir: &str, out: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(root.join(dir))? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let kind = entry.file_type()?;
        if kind.is_dir() && name != ".git" && name != "node_modules" {
            let path = if dir.is_empty() {
                name
            } else {
                format!("{dir}/{name}")
            };
            find(root, &path, out)?;
        } else if kind.is_file() && name == "SKILL.md" {
            out.push(dir.to_owned());
        }
    }
    Ok(())
}

fn read(root: &Path, dir: String) -> Skill {
    let folder = root.join(&dir);
    let fallback = dir.rsplit('/').next().unwrap_or_default().to_owned();
    let mut skill = Skill {
        dir,
        name: fallback,
        description: String::new(),
        files: 0,
        bytes: 0,
        warnings: Vec::new(),
        problem: None,
        hashes: FileHashes::new(),
    };

    let text = fs::read(folder.join("SKILL.md")).unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    let Some((header, body)) = split_header(&text) else {
        skill.problem = Some(SkillProblem::InvalidHeader);
        return skill;
    };
    let field = |name: &str| header.get(name).and_then(Value::as_str).map(str::trim);
    let (Some(name), Some(description)) = (field("name"), field("description")) else {
        skill.problem = Some(SkillProblem::InvalidHeader);
        return skill;
    };
    skill.name = name.to_owned();
    skill.description = description.to_owned();
    if !valid_name(name) {
        skill.problem = Some(SkillProblem::InvalidName);
        return skill;
    }

    let Ok(files) = list_files(&folder) else {
        skill.problem = Some(SkillProblem::UnsafeFiles);
        return skill;
    };
    skill.files = files.len();
    skill.bytes = files
        .iter()
        .filter_map(|f| folder.join(f).metadata().ok())
        .map(|m| m.len())
        .sum();
    if skill.files > MAX_FILES || skill.bytes > MAX_BYTES {
        skill.problem = Some(SkillProblem::TooLarge);
        return skill;
    }

    let mut scripts = 0;
    for file in files {
        let Ok(bytes) = fs::read(folder.join(&file)) else {
            skill.problem = Some(SkillProblem::UnsafeFiles);
            return skill;
        };
        scripts += usize::from(is_script(&file, &bytes));
        skill.hashes.insert(file, hash(&bytes));
    }
    if scripts > 0 {
        skill
            .warnings
            .push(SkillWarning::Scripts { count: scripts });
    }
    skill.warnings.extend(text_warnings(&header, body));
    skill
}

/// Avisos sobre um texto que o agente lê.
pub(crate) fn text_warnings(header: &Mapping, body: &str) -> Vec<SkillWarning> {
    let mut warnings = Vec::new();
    if header.contains_key("hooks") {
        warnings.push(SkillWarning::Hooks);
    }
    if let Some(tools) = header
        .get("allowed-tools")
        .map(tool_list)
        .filter(|t| !t.is_empty())
    {
        warnings.push(SkillWarning::AllowedTools { tools });
    }
    if body.contains("!`") || body.contains("```!") {
        warnings.push(SkillWarning::InlineCommands);
    }
    warnings
}

pub(crate) fn split_header(text: &str) -> Option<(Mapping, &str)> {
    let text = text.trim_start_matches('\u{feff}');
    let rest = text
        .strip_prefix("---")?
        .trim_start_matches([' ', '\r'])
        .strip_prefix('\n')?;
    let mut end = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            let header = serde_yaml_ng::from_str(&rest[..end]).ok()?;
            return Some((header, &rest[end + line.len()..]));
        }
        end += line.len();
    }
    None
}

fn valid_name(name: &str) -> bool {
    name.len() <= 64
        && !is_reserved(name)
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Nomes que o Windows não aceita como pasta.
fn is_reserved(name: &str) -> bool {
    matches!(name, "con" | "prn" | "aux" | "nul")
        || (name.len() == 4
            && (name.starts_with("com") || name.starts_with("lpt"))
            && name.ends_with(|c: char| c.is_ascii_digit()))
}

fn tool_list(value: &Value) -> String {
    match value {
        Value::String(text) => text.trim().to_owned(),
        Value::Sequence(items) => items
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    }
}

pub(crate) fn is_script(file: &str, bytes: &[u8]) -> bool {
    let extension = file
        .rsplit('/')
        .next()
        .and_then(|n| n.rsplit_once('.'))
        .map(|(_, e)| e);
    extension.is_some_and(|e| SCRIPTS.contains(&e.to_ascii_lowercase().as_str()))
        || bytes.starts_with(b"#!")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn write(root: &Path, file: &str, text: &str) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub(crate) fn skill_text(name: &str) -> String {
        format!("---\nname: {name}\ndescription: Faz algo\n---\nTexto\n")
    }

    #[test]
    fn encontra_skills_e_avisos() {
        let dir = tempfile::tempdir().unwrap();
        let header = "---\r\nname: deploy\r\ndescription: >\r\n  Publica\r\n  o site\r\nallowed-tools: [Bash, Read]\r\nhooks: {}\r\n---\r\nEstado: !`git status`\r\n";
        write(dir.path(), "skills/deploy/SKILL.md", header);
        write(dir.path(), "skills/deploy/scripts/run", "#!/bin/sh\n");
        write(dir.path(), "skills/deploy/a.PY", "");
        write(dir.path(), ".git/x/SKILL.md", &skill_text("escondida"));
        let skills = scan(dir.path()).unwrap();
        assert_eq!(skills.len(), 1);
        let skill = &skills[0];
        assert_eq!((skill.name.as_str(), skill.files), ("deploy", 3));
        assert_eq!(skill.description, "Publica o site");
        assert_eq!(
            skill.warnings,
            [
                SkillWarning::Scripts { count: 2 },
                SkillWarning::Hooks,
                SkillWarning::AllowedTools {
                    tools: "Bash, Read".into()
                },
                SkillWarning::InlineCommands,
            ]
        );
    }

    #[test]
    fn copias_identicas_aparecem_uma_vez() {
        let dir = tempfile::tempdir().unwrap();
        for place in [".claude/skills/a", ".agents/skills/a"] {
            write(dir.path(), &format!("{place}/SKILL.md"), &skill_text("a"));
        }
        assert_eq!(scan(dir.path()).unwrap().len(), 1);
    }

    #[test]
    fn nome_perigoso_ou_cabecalho_ruim_vira_problema() {
        let dir = tempfile::tempdir().unwrap();
        for (i, name) in ["../fora", "Com Espaco", "a--b", "nul", "com1", "\"\""]
            .iter()
            .enumerate()
        {
            write(dir.path(), &format!("{i}/SKILL.md"), &skill_text(name));
        }
        write(dir.path(), "z/SKILL.md", "sem cabeçalho");
        let problems: Vec<_> = scan(dir.path())
            .unwrap()
            .into_iter()
            .map(|s| s.problem)
            .collect();
        assert_eq!(problems[..6], [Some(SkillProblem::InvalidName); 6]);
        assert_eq!(problems[6], Some(SkillProblem::InvalidHeader));
    }
}

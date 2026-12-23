use std::{io, path::Path};

use crate::Agent;

/// Abre o agente em um terminal novo, já na pasta do projeto.
#[cfg(windows)]
pub fn open_agent(agent: Agent, project: &Path) -> io::Result<()> {
    use std::{
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // Caminho absoluto: pelo nome, o Windows poderia achar um executável dentro do próprio projeto.
    let program = agent.program().map_err(io::Error::other)?;
    let program = program
        .to_str()
        .filter(|p| !p.contains(['"', '%']))
        .ok_or_else(|| io::Error::other("caminho do agente não suportado"))?;
    // A pasta do projeto vai como diretório de trabalho, sem passar pela linha de comando.
    Command::new("cmd.exe")
        .raw_arg(format!("/d /s /c \"start \"\" \"{program}\"\""))
        .current_dir(project)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

#[cfg(not(windows))]
pub fn open_agent(_: Agent, _: &Path) -> io::Result<()> {
    Err(io::Error::other(
        "abrir no terminal só está pronto no Windows",
    ))
}

//! Executa a CLI de um agente sem janela e com tempo limite.

use std::{
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

pub(crate) struct Output {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum RunError {
    #[error("tempo esgotado")]
    TimedOut,
    #[error("cancelado")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub(crate) fn run(
    command: &mut Command,
    input: Option<String>,
    timeout: Duration,
    stop: &AtomicBool,
) -> Result<Output, RunError> {
    command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn()?;
    if let (Some(input), Some(mut pipe)) = (input, child.stdin.take()) {
        // Em outra thread: um texto grande travaria se o programa ainda não estivesse lendo.
        thread::spawn(move || pipe.write_all(input.as_bytes()));
    }
    let stdout = read_all(child.stdout.take());
    let stderr = read_all(child.stderr.take());
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        let cancelled = stop.load(Ordering::Relaxed);
        if cancelled || start.elapsed() > timeout {
            kill_tree(&mut child);
            return Err(if cancelled {
                RunError::Cancelled
            } else {
                RunError::TimedOut
            });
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

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Instalados pelo npm, os agentes são um `.cmd` que abre outro processo: encerra os dois.
fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        use std::os::windows::process::CommandExt;
        let taskkill = std::path::Path::new(&root).join("System32\\taskkill.exe");
        let _ = Command::new(taskkill)
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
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

//! Editores conhecidos. A interface escolhe um id desta lista, nunca um comando livre.

use std::{path::Path, process::Command};

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Editor {
    pub id: &'static str,
    pub name: &'static str,
}

const EDITORS: [Editor; 5] = [
    Editor {
        id: "code",
        name: "VS Code",
    },
    Editor {
        id: "cursor",
        name: "Cursor",
    },
    Editor {
        id: "windsurf",
        name: "Windsurf",
    },
    Editor {
        id: "zed",
        name: "Zed",
    },
    Editor {
        id: "codium",
        name: "VSCodium",
    },
];

pub fn installed() -> Vec<Editor> {
    EDITORS
        .into_iter()
        .filter(|e| which::which(e.id).is_ok())
        .collect()
}

pub fn open(editor: Editor, path: &Path) -> std::io::Result<()> {
    let program = which::which(editor.id).map_err(std::io::Error::other)?;
    let mut command = Command::new(program);
    command.arg(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.spawn().map(drop)
}

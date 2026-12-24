//! Avisos do Tensora: uma janelinha própria no canto da tela. Quando ela atrapalharia
//! (jogo ou apresentação em tela cheia), o aviso vai para a Central de Notificações do Windows.

use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const MAX_IMAGE: usize = 1_000_000;
/// Tamanho da janela, com a margem que a sombra ocupa.
const SIZE: (f64, f64) = (424.0, 156.0);
/// A Central de Notificações guarda os avisos por três dias.
const KEEP: Duration = Duration::from_secs(3 * 24 * 60 * 60);
#[cfg(windows)]
const ICON: &[u8] = include_bytes!("../icons/128x128@2x.png");

#[derive(Debug, Clone, Deserialize)]
pub struct Notice {
    /// O que a janela desenha. Aqui só interessam os textos.
    view: Value,
    /// Devolvido à interface no clique, para abrir a tela certa.
    target: Value,
    /// PNG para a Central de Notificações.
    icon: Vec<u8>,
}

#[derive(Default)]
struct Queue {
    waiting: VecDeque<Notice>,
    current: Option<Value>,
    /// Nome da janela aberta. Muda a cada vez, porque fechar não é imediato.
    window: Option<String>,
}

/// Onde as imagens ficam. O Windows só aceita arquivos.
pub struct Notifier {
    dir: PathBuf,
    /// Nos testes, os avisos vão para um arquivo em vez da tela da pessoa.
    record: bool,
    next: AtomicU32,
    queue: Mutex<Queue>,
}

impl Notifier {
    pub fn new(data: &Path, id: &str, record: bool) -> Self {
        let dir = data.join("notifications");
        let _ = fs::create_dir_all(&dir);
        remove_old(&dir);
        #[cfg(windows)]
        if !record {
            // Sem o registro, o aviso ainda aparece, só que sem o nome e o ícone do Tensora.
            let _ = register(&dir, id);
        }
        #[cfg(not(windows))]
        let _ = id;
        Self {
            dir,
            record,
            next: AtomicU32::new(0),
            queue: Mutex::default(),
        }
    }

    pub fn show(&self, app: &AppHandle, notice: Notice) -> Result<(), String> {
        if self.record {
            return record(&self.dir, &notice, &self.save(&notice.icon)?);
        }
        if !busy() && self.enqueue(app, notice.clone()).is_ok() {
            return Ok(());
        }
        let icon = self.save(&notice.icon)?;
        display(app, notice, &icon)
    }

    fn enqueue(&self, app: &AppHandle, notice: Notice) -> tauri::Result<()> {
        let mut queue = self.queue.lock().unwrap();
        if queue.window.is_none() {
            let label = format!("notice-{}", self.next.fetch_add(1, Ordering::Relaxed));
            open_window(app, &label)?;
            queue.window = Some(label);
        }
        queue.waiting.push_back(notice);
        Ok(())
    }

    pub fn next(&self, window: &WebviewWindow) -> Option<Value> {
        let mut queue = self.queue.lock().unwrap();
        if queue.window.as_deref() != Some(window.label()) {
            return None;
        }
        let Some(notice) = queue.waiting.pop_front() else {
            *queue = Queue::default();
            let _ = window.destroy();
            return None;
        };
        chime();
        queue.current = Some(notice.target);
        Some(notice.view)
    }

    pub fn current(&self) -> Option<Value> {
        self.queue.lock().unwrap().current.clone()
    }

    fn save(&self, bytes: &[u8]) -> Result<PathBuf, String> {
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.len() > MAX_IMAGE {
            return Err("imagem inválida".into());
        }
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        let path = self.dir.join(format!("{}-{n}.png", crate::now()));
        fs::write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

/// Canto de baixo, à direita, acima da barra de tarefas. Não tira o foco do que a pessoa está fazendo.
fn open_window(app: &AppHandle, label: &str) -> tauri::Result<()> {
    let mut builder =
        WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html#notice".into()))
            .title("Tensora")
            .inner_size(SIZE.0, SIZE.1)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .focusable(false);
    if let Some(monitor) = app.primary_monitor()? {
        let (area, scale) = (monitor.work_area(), monitor.scale_factor());
        let right = (area.position.x as f64 + area.size.width as f64) / scale;
        let bottom = (area.position.y as f64 + area.size.height as f64) / scale;
        builder = builder.position(right - SIZE.0 - 4.0, bottom - SIZE.1 - 4.0);
    }
    builder.build()?;
    Ok(())
}

/// Tela cheia, apresentação ou sessão bloqueada.
#[cfg(windows)]
fn busy() -> bool {
    use windows_sys::Win32::UI::Shell::{
        QUNS_ACCEPTS_NOTIFICATIONS, QUNS_APP, SHQueryUserNotificationState,
    };
    let mut state = 0;
    // SAFETY: o ponteiro é de uma variável local válida.
    let result = unsafe { SHQueryUserNotificationState(&mut state) };
    result == 0 && state != QUNS_ACCEPTS_NOTIFICATIONS && state != QUNS_APP
}

#[cfg(not(windows))]
fn busy() -> bool {
    false
}

/// O som de notificação que a pessoa escolheu no Windows.
fn chime() {
    #[cfg(windows)]
    {
        use windows_sys::{
            Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_NODEFAULT},
            w,
        };
        // SAFETY: o nome é uma constante terminada em zero.
        unsafe {
            PlaySoundW(
                w!("Notification.Default"),
                std::ptr::null_mut(),
                SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }
}

fn remove_old(dir: &Path) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > KEEP));
        if old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn record(dir: &Path, notice: &Notice, icon: &Path) -> Result<(), String> {
    use std::io::Write;

    let line = json!({ "view": notice.view, "target": notice.target, "icon": icon });
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("log.jsonl"))
        .and_then(|mut file| writeln!(file, "{line}"))
        .map_err(|e| e.to_string())
}

/// Nome e ícone que o Windows mostra no topo do aviso.
#[cfg(windows)]
fn register(dir: &Path, id: &str) -> std::io::Result<()> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    // Fora da pasta das imagens temporárias, para não ser apagado.
    let icon = dir.with_file_name("notification-icon.png");
    fs::write(&icon, ICON)?;
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(format!(r"Software\Classes\AppUserModelId\{id}"))?;
    key.set_value("DisplayName", &"Tensora Launcher")?;
    key.set_value("IconUri", &icon.as_os_str())?;
    key.set_value("IconBackgroundColor", &"FF050505")
}

#[cfg(windows)]
fn display(app: &AppHandle, notice: Notice, icon: &Path) -> Result<(), String> {
    use tauri_winrt_notification::{IconCrop, Toast};

    let text = |name: &str| notice.view[name].as_str().unwrap_or_default();
    let (handle, target) = (app.clone(), notice.target.clone());
    Toast::new(&app.config().identifier)
        .title(text("kicker"))
        .text1(text("title"))
        .text2(text("body"))
        .icon(icon, IconCrop::Square, "")
        .on_activated(move |_| {
            crate::open_from_notice(&handle, &target);
            Ok(())
        })
        .show()
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn display(_: &AppHandle, _: Notice, _: &Path) -> Result<(), String> {
    Err("notificações ainda não existem neste sistema".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_aceita_png_e_apaga_o_antigo() {
        let data = std::env::temp_dir().join(format!("tensora-avisos-{}", std::process::id()));
        let notifier = Notifier::new(&data, "teste", true);
        assert!(notifier.save(b"<svg/>").is_err());
        let png = notifier.save(b"\x89PNG\r\n\x1a\nx").unwrap();
        let again = notifier.save(b"\x89PNG\r\n\x1a\nx").unwrap();
        assert_ne!(png, again);

        let old = std::time::SystemTime::now() - KEEP - Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(&png)
            .and_then(|f| f.set_modified(old))
            .unwrap();
        remove_old(&notifier.dir);
        assert!(!png.exists() && again.exists());
        fs::remove_dir_all(&data).unwrap();
    }
}

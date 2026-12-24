//! Ícone perto do relógio. Enquanto ele existe, fechar a janela só a esconde.

use serde::Deserialize;
use tauri::{
    AppHandle, Manager,
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

const ID: &str = "main";
const OPEN: &str = "tray-open";
const QUIT: &str = "tray-quit";

/// A interface manda os textos porque é ela que sabe o idioma.
#[derive(Deserialize)]
pub struct Labels {
    open: String,
    quit: String,
}

/// Cria o ícone ou troca os textos dele. Sem textos, tira o ícone.
pub fn set(app: &AppHandle, labels: Option<Labels>) -> tauri::Result<()> {
    let Some(labels) = labels else {
        app.remove_tray_by_id(ID);
        return Ok(());
    };
    let menu = MenuBuilder::new(app)
        .text(OPEN, labels.open)
        .separator()
        .text(QUIT, labels.quit)
        .build()?;
    if let Some(tray) = app.tray_by_id(ID) {
        return tray.set_menu(Some(menu));
    }
    let mut tray = TrayIconBuilder::with_id(ID)
        .menu(&menu)
        .tooltip("Tensora Launcher")
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn active(app: &AppHandle) -> bool {
    app.tray_by_id(ID).is_some()
}

pub fn on_menu(app: &AppHandle, id: &str) {
    match id {
        OPEN => show_main(app),
        QUIT => app.exit(0),
        _ => {}
    }
}

/// Traz a janela para a frente, esteja escondida, minimizada ou atrás de outras.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

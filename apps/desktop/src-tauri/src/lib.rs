use std::{
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use launcher_core::{AppError, CloneRequest, EditorChoice, Launcher, LibraryItem, SearchOutcome};
use launcher_domain::{CloneProgress, Project, SearchParams, UpdateStatus};
use launcher_github::GithubClient;
use launcher_storage::Storage;
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type App = Launcher<GithubClient>;
type Reply<T> = Result<T, AppError>;

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

#[tauri::command]
async fn search_repos(app: State<'_, App>, params: SearchParams) -> Reply<SearchOutcome> {
    app.search(&params, now()).await
}

#[tauri::command]
async fn get_readme(app: State<'_, App>, full_name: String) -> Reply<Option<String>> {
    app.readme(&full_name, now()).await
}

#[tauri::command]
async fn get_clone_parent(app: State<'_, App>) -> Reply<Option<String>> {
    app.clone_parent().await
}

#[tauri::command]
async fn pick_folder(handle: AppHandle, start: Option<String>) -> Reply<Option<String>> {
    let mut dialog = handle.dialog().file();
    if let Some(window) = handle.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    if let Some(start) = start {
        dialog = dialog.set_directory(start);
    }
    let Some(folder) = dialog.blocking_pick_folder() else {
        return Ok(None);
    };
    let path = folder.into_path().map_err(AppError::unexpected)?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn clone_project(
    app: State<'_, App>,
    request: CloneRequest,
    on_progress: Channel<CloneProgress>,
) -> Reply<Project> {
    let mut last: Option<Instant> = None;
    app.clone_project(request, now(), move |progress| {
        // A libgit2 avisa a cada objeto; a tela não precisa de tudo isso.
        if last.is_none_or(|at| at.elapsed() >= PROGRESS_INTERVAL) {
            last = Some(Instant::now());
            let _ = on_progress.send(progress);
        }
    })
    .await
}

#[tauri::command]
fn cancel_clone(app: State<'_, App>, full_name: String) {
    app.cancel_clone(&full_name);
}

#[tauri::command]
async fn get_library(app: State<'_, App>) -> Reply<Vec<LibraryItem>> {
    app.library().await
}

#[tauri::command]
async fn get_project_size(app: State<'_, App>, id: i64) -> Reply<u64> {
    app.project_size(id).await
}

#[tauri::command]
async fn check_update(app: State<'_, App>, id: i64) -> Reply<UpdateStatus> {
    app.check_update(id).await
}

#[tauri::command]
async fn update_project(app: State<'_, App>, id: i64) -> Reply<()> {
    app.update_project(id).await
}

#[tauri::command]
async fn forget_project(app: State<'_, App>, id: i64) -> Reply<()> {
    app.forget_project(id).await
}

#[tauri::command]
async fn trash_project(app: State<'_, App>, id: i64) -> Reply<()> {
    app.trash_project(id).await
}

#[tauri::command]
async fn get_editors(app: State<'_, App>) -> Reply<EditorChoice> {
    app.editors().await
}

#[tauri::command]
async fn choose_editor(app: State<'_, App>, id: String) -> Reply<()> {
    app.choose_editor(&id).await
}

#[tauri::command]
async fn open_in_editor(app: State<'_, App>, id: i64) -> Reply<()> {
    app.open_in_editor(id, now()).await
}

#[tauri::command]
async fn open_folder(handle: AppHandle, app: State<'_, App>, id: i64) -> Reply<()> {
    let path = app.project_path(id).await?;
    handle
        .opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(AppError::unexpected)?;
    app.mark_used(id, now()).await
}

fn data_dir(handle: &AppHandle) -> tauri::Result<PathBuf> {
    // Permite testar sem tocar nos dados reais. Só existe em compilações de desenvolvimento.
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("LAUNCHER_DATA_DIR") {
        return Ok(dir.into());
    }
    handle.path().app_data_dir()
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = data_dir(app.handle())?;
            std::fs::create_dir_all(&dir)?;
            let launcher = tauri::async_runtime::block_on(async {
                let storage = Storage::open(&dir.join("launcher.db")).await?;
                let launcher = Launcher::new(GithubClient::new()?, storage);
                launcher.clean_cache(now()).await?;
                Ok::<_, Box<dyn std::error::Error>>(launcher)
            })?;
            app.manage(launcher);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            search_repos,
            get_readme,
            get_clone_parent,
            pick_folder,
            clone_project,
            cancel_clone,
            get_library,
            get_project_size,
            check_update,
            update_project,
            forget_project,
            trash_project,
            get_editors,
            choose_editor,
            open_in_editor,
            open_folder
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o aplicativo");
}

mod notifications;
mod tray;

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use notifications::{Notice, Notifier};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent, ipc::Channel};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tensora_agents::{Agent, AgentHome, AgentStatus, Model};
use tensora_core::{
    AccountView, Answer, AppError, ChatTurn, ChatView, CloneRequest, Edition, EditorChoice,
    Explanation, Extension, FavoritesView, InstalledPluginView, Launcher, LibraryItem, LoginCode,
    Paths, PlanView, ProgressView, ReleaseFeed, Reward, SearchOutcome, SkillSource, Turn,
};
use tensora_domain::{
    Account, CloneProgress, ExtensionHint, Profile, Repo, RepoDetails, SearchParams, UpdateStatus,
};
use tensora_github::{Config, GithubClient};
use tensora_storage::Storage;

type App = Launcher<GithubClient>;
type Reply<T> = Result<T, AppError>;

/// Client ID do OAuth App do Tensora. É público. Vazio, o login não aparece.
const GITHUB_CLIENT_ID: &str = "Ov23liFHvIFdfkn5GknL";
/// Onde as edições de notícias são publicadas. Vazio usa só a que vem com o app.
const NEWS_URL: &str =
    "https://raw.githubusercontent.com/gabrielsantos2000/tensora-launcher/noticias";
/// Nome no cofre de senhas do sistema.
const SECRETS: &str = "dev.tensora.desktop";

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// A libgit2 avisa a cada objeto; a tela não precisa de tudo isso.
fn throttled(channel: Channel<CloneProgress>) -> impl FnMut(CloneProgress) + Send + 'static {
    let mut last: Option<Instant> = None;
    move |progress| {
        if last.is_none_or(|at| at.elapsed() >= PROGRESS_INTERVAL) {
            last = Some(Instant::now());
            let _ = channel.send(progress);
        }
    }
}

/// Avisa a interface sobre XP e conquistas, de qualquer tela.
fn announce(handle: &AppHandle, reward: Reward) {
    if !reward.is_empty() {
        let _ = handle.emit("reward", &reward);
    }
}

#[tauri::command]
async fn get_progress(app: State<'_, App>) -> Reply<ProgressView> {
    app.progress(now()).await
}

#[tauri::command]
async fn get_account(app: State<'_, App>) -> Reply<AccountView> {
    app.account().await
}

#[tauri::command]
async fn get_profile(app: State<'_, App>) -> Reply<Profile> {
    app.profile(now()).await
}

#[tauri::command]
async fn get_repo(app: State<'_, App>, full_name: String) -> Reply<Repo> {
    app.repo(&full_name, now()).await
}

#[tauri::command]
async fn start_login(app: State<'_, App>) -> Reply<LoginCode> {
    app.start_login().await
}

#[tauri::command]
async fn finish_login(app: State<'_, App>) -> Reply<Account> {
    app.finish_login().await
}

#[tauri::command]
fn cancel_login(app: State<'_, App>) {
    app.cancel_login();
}

#[tauri::command]
async fn logout(app: State<'_, App>) -> Reply<()> {
    app.logout().await
}

#[tauri::command]
async fn search_repos(app: State<'_, App>, params: SearchParams) -> Reply<SearchOutcome> {
    app.search(&params, now()).await
}

#[tauri::command]
async fn ask_assistant(
    app: State<'_, App>,
    agent: Agent,
    model: Option<String>,
    history: Vec<Turn>,
    question: String,
    today: String,
) -> Reply<Answer> {
    app.ask(agent, model, &history, &question, &today, now())
        .await
}

#[tauri::command]
async fn get_agent_models(app: State<'_, App>, agent: Agent) -> Reply<Vec<Model>> {
    app.agent_models(agent).await
}

#[tauri::command]
async fn get_chats(app: State<'_, App>) -> Reply<Vec<ChatView>> {
    app.chats().await
}

#[tauri::command]
async fn get_chat(app: State<'_, App>, id: i64) -> Reply<Vec<ChatTurn>> {
    app.chat(id).await
}

#[tauri::command]
async fn save_chat(app: State<'_, App>, id: Option<i64>, turns: Vec<ChatTurn>) -> Reply<i64> {
    app.save_chat(id, &turns, now()).await
}

#[tauri::command]
async fn remove_chat(app: State<'_, App>, id: Option<i64>) -> Reply<()> {
    app.remove_chat(id).await
}

#[tauri::command]
fn cancel_question(app: State<'_, App>) {
    app.cancel_question();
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
async fn set_clone_parent(app: State<'_, App>, parent: String) -> Reply<()> {
    app.set_clone_parent(&parent).await
}

#[tauri::command]
async fn get_repo_details(app: State<'_, App>, full_name: String) -> Reply<RepoDetails> {
    app.details(&full_name, now()).await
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
    handle: AppHandle,
    app: State<'_, App>,
    request: CloneRequest,
    on_progress: Channel<CloneProgress>,
) -> Reply<()> {
    let reward = app
        .clone_project(request, now(), throttled(on_progress))
        .await?;
    announce(&handle, reward);
    Ok(())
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
async fn open_in_editor(handle: AppHandle, app: State<'_, App>, id: i64) -> Reply<()> {
    announce(&handle, app.open_in_editor(id, now()).await?);
    Ok(())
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

#[tauri::command]
async fn get_agents(app: State<'_, App>) -> Reply<Vec<AgentStatus>> {
    Ok(app.agents())
}

#[tauri::command]
async fn get_extension_hint(
    app: State<'_, App>,
    full_name: String,
) -> Reply<Option<ExtensionHint>> {
    app.extension_hint(&full_name, now()).await
}

#[tauri::command]
async fn find_skills(
    app: State<'_, App>,
    full_name: String,
    on_progress: Channel<CloneProgress>,
) -> Reply<SkillSource> {
    app.find_skills(&full_name, throttled(on_progress)).await
}

#[tauri::command]
fn cancel_find_skills(app: State<'_, App>, full_name: String) {
    app.cancel_find_skills(&full_name);
}

#[tauri::command]
async fn plan_skills(
    app: State<'_, App>,
    full_name: String,
    dirs: Vec<String>,
    agents: Vec<Agent>,
    project: Option<i64>,
) -> Reply<PlanView> {
    app.plan_skills(&full_name, dirs, agents, project).await
}

#[tauri::command]
async fn apply_plan(handle: AppHandle, app: State<'_, App>, id: u64) -> Reply<()> {
    announce(&handle, app.apply_plan(id, now()).await?);
    Ok(())
}

#[tauri::command]
async fn plan_plugin(
    app: State<'_, App>,
    full_name: String,
    name: String,
    project: Option<i64>,
) -> Reply<PlanView> {
    app.plan_plugin(&full_name, name, project).await
}

#[tauri::command]
async fn get_plugins(app: State<'_, App>) -> Reply<Vec<InstalledPluginView>> {
    app.plugins().await
}

#[tauri::command]
async fn plan_plugin_update(
    app: State<'_, App>,
    id: i64,
    on_progress: Channel<CloneProgress>,
) -> Reply<PlanView> {
    app.plan_plugin_update(id, throttled(on_progress)).await
}

#[tauri::command]
async fn remove_plugin(app: State<'_, App>, id: i64) -> Reply<()> {
    app.remove_plugin(id).await
}

#[tauri::command]
async fn open_in_agent(handle: AppHandle, app: State<'_, App>, id: i64, agent: Agent) -> Reply<()> {
    announce(&handle, app.open_in_agent(id, agent, now()).await?);
    Ok(())
}

#[tauri::command]
async fn get_extensions(app: State<'_, App>) -> Reply<Vec<Extension>> {
    app.extensions().await
}

#[tauri::command]
async fn get_latest_commit(app: State<'_, App>, full_name: String) -> Reply<String> {
    app.latest_commit(&full_name).await
}

#[tauri::command]
async fn plan_update(
    app: State<'_, App>,
    id: i64,
    on_progress: Channel<CloneProgress>,
) -> Reply<PlanView> {
    app.plan_update(id, throttled(on_progress)).await
}

#[tauri::command]
async fn remove_extension(app: State<'_, App>, id: i64) -> Reply<()> {
    app.remove_extension(id).await
}

#[tauri::command]
async fn get_favorites(app: State<'_, App>) -> Reply<FavoritesView> {
    app.favorites().await
}

#[tauri::command]
async fn add_favorite(app: State<'_, App>, repo: Repo) -> Reply<()> {
    app.add_favorite(&repo, now()).await
}

#[tauri::command]
async fn remove_favorite(app: State<'_, App>, full_name: String) -> Reply<()> {
    app.remove_favorite(&full_name).await
}

#[tauri::command]
async fn create_collection(app: State<'_, App>, name: String) -> Reply<i64> {
    app.create_collection(&name).await
}

#[tauri::command]
async fn rename_collection(app: State<'_, App>, id: i64, name: String) -> Reply<()> {
    app.rename_collection(id, &name).await
}

#[tauri::command]
async fn remove_collection(app: State<'_, App>, id: i64) -> Reply<()> {
    app.remove_collection(id).await
}

#[tauri::command]
async fn set_in_collection(app: State<'_, App>, id: i64, full_name: String, on: bool) -> Reply<()> {
    app.set_in_collection(id, &full_name, on).await
}

/// Edições de notícias. Sem `refresh`, só as que já estão guardadas.
#[tauri::command]
async fn get_editions(app: State<'_, App>, refresh: bool) -> Reply<Vec<Edition>> {
    Ok(app.editions(refresh, now()).await)
}

#[tauri::command]
async fn get_releases(app: State<'_, App>) -> Reply<ReleaseFeed> {
    app.releases().await
}

#[tauri::command]
async fn check_releases(app: State<'_, App>, force: bool) -> Reply<ReleaseFeed> {
    app.check_releases(force, now()).await
}

#[tauri::command]
async fn mark_releases_seen(app: State<'_, App>) -> Reply<()> {
    app.mark_releases_seen().await
}

#[tauri::command]
async fn explain_repo(
    app: State<'_, App>,
    agent: Agent,
    full_name: String,
    language: String,
) -> Reply<Explanation> {
    app.explain(agent, &full_name, &language, now()).await
}

#[tauri::command]
async fn summarize_release(
    app: State<'_, App>,
    agent: Agent,
    full_name: String,
    language: String,
) -> Reply<Vec<String>> {
    app.summarize_release(agent, &full_name, &language, now())
        .await
}

#[tauri::command]
fn cancel_reading(app: State<'_, App>) {
    app.cancel_reading();
}

#[tauri::command]
async fn notify(
    handle: AppHandle,
    notifier: State<'_, Notifier>,
    notice: Notice,
) -> Result<(), String> {
    notifier.show(&handle, notice)
}

/// A janela do aviso pede o próximo. Sem mais nenhum, ela é fechada.
#[tauri::command]
fn next_notice(window: WebviewWindow, notifier: State<'_, Notifier>) -> Option<serde_json::Value> {
    notifier.next(&window)
}

#[tauri::command]
fn open_notice(handle: AppHandle, notifier: State<'_, Notifier>) {
    if let Some(target) = notifier.current() {
        open_from_notice(&handle, &target);
    }
}

/// Clique no aviso: traz a janela para a frente e diz à interface o que abrir.
fn open_from_notice(handle: &AppHandle, target: &serde_json::Value) {
    tray::show_main(handle);
    let _ = handle.emit("notice-opened", target);
}

/// Liga ou desliga o ícone perto do relógio. Síncrono: menus só podem ser criados na thread principal.
#[tauri::command]
fn set_tray(handle: AppHandle, labels: Option<tray::Labels>) -> Result<(), String> {
    if isolated() {
        return Ok(());
    }
    tray::set(&handle, labels).map_err(|e| e.to_string())
}

/// Com dados de teste, nada aparece no Windows, a não ser que o teste peça.
fn isolated() -> bool {
    dev_override("TENSORA_DATA_DIR").is_some() && dev_override("TENSORA_REAL_NOTICES").is_none()
}

/// Pastas dos agentes. Em desenvolvimento, TENSORA_HOME troca a pasta do usuário nos testes.
fn agent_home() -> Option<AgentHome> {
    #[cfg(debug_assertions)]
    if let Some(home) = std::env::var_os("TENSORA_HOME") {
        return Some(AgentHome::new(home.into()));
    }
    AgentHome::from_env()
}

/// Em desenvolvimento, os testes trocam o GitHub e o cofre por versões próprias.
fn dev_override(_name: &str) -> Option<String> {
    #[cfg(debug_assertions)]
    return std::env::var(_name).ok();
    #[cfg(not(debug_assertions))]
    None
}

fn github_config() -> Config {
    let mut config = Config::new(GITHUB_CLIENT_ID);
    config.news = NEWS_URL.into();
    for (name, field) in [
        ("TENSORA_GITHUB_CLIENT_ID", &mut config.client_id),
        ("TENSORA_GITHUB_API", &mut config.api),
        ("TENSORA_GITHUB_WEB", &mut config.web),
        ("TENSORA_NEWS_URL", &mut config.news),
    ] {
        if let Some(value) = dev_override(name) {
            *field = value;
        }
    }
    config
}

/// Esvazia as cópias temporárias da última sessão sem atrasar a abertura.
fn fresh_sources(data: &Path) -> PathBuf {
    let (sources, old) = (data.join("sources"), data.join("sources-old"));
    let _ = std::fs::rename(&sources, &old);
    std::thread::spawn(move || std::fs::remove_dir_all(old));
    sources
}

fn data_dir(handle: &AppHandle) -> tauri::Result<PathBuf> {
    // Permite testar sem tocar nos dados reais. Só existe em compilações de desenvolvimento.
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("TENSORA_DATA_DIR") {
        return Ok(dir.into());
    }
    handle.path().app_data_dir()
}

pub fn run() {
    let mut context = tauri::generate_context!();
    let id = dev_override("TENSORA_IDENTIFIER");
    let mut builder = tauri::Builder::default();
    // Um Tensora por vez: abrir de novo traz de volta o que está na bandeja.
    // Os testes abrem vários, cada um com a própria pasta.
    if id.is_some() || dev_override("TENSORA_DATA_DIR").is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::show_main(app);
        }));
    }
    if let Some(id) = id {
        context.config_mut().identifier = id;
    }
    builder
        .on_menu_event(|app, event| tray::on_menu(app, event.id().as_ref()))
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            let app = window.app_handle();
            match event {
                WindowEvent::CloseRequested { api, .. }
                    if tray::active(app) && window.hide().is_ok() =>
                {
                    api.prevent_close();
                    let _ = app.emit("hidden", ());
                }
                // Um aviso ainda na tela não segura o app aberto.
                WindowEvent::Destroyed => app.exit(0),
                _ => {}
            }
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = data_dir(app.handle())?;
            std::fs::create_dir_all(&dir)?;
            let paths = Paths {
                sources: fresh_sources(&dir),
                agents: agent_home().ok_or("pasta do usuário não encontrada")?,
                secrets: dev_override("TENSORA_SECRETS").unwrap_or_else(|| SECRETS.into()),
            };
            let launcher = tauri::async_runtime::block_on(async {
                let storage = Storage::open(&dir.join("tensora.db")).await?;
                let launcher = Launcher::new(GithubClient::new(github_config())?, storage, paths);
                launcher.clean_cache(now()).await?;
                launcher.restore_account().await;
                Ok::<_, Box<dyn std::error::Error>>(launcher)
            })?;
            app.manage(launcher);
            // Nos testes, os avisos ficam em arquivo.
            app.manage(Notifier::new(&dir, &app.config().identifier, isolated()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            search_repos,
            ask_assistant,
            cancel_question,
            get_agent_models,
            get_chats,
            get_chat,
            save_chat,
            remove_chat,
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
            open_folder,
            get_agents,
            get_extension_hint,
            find_skills,
            cancel_find_skills,
            plan_skills,
            apply_plan,
            get_extensions,
            get_latest_commit,
            plan_update,
            remove_extension,
            plan_plugin,
            get_plugins,
            plan_plugin_update,
            remove_plugin,
            open_in_agent,
            get_progress,
            set_clone_parent,
            get_repo_details,
            get_account,
            get_profile,
            get_repo,
            start_login,
            finish_login,
            cancel_login,
            logout,
            get_favorites,
            add_favorite,
            remove_favorite,
            create_collection,
            rename_collection,
            remove_collection,
            set_in_collection,
            get_editions,
            get_releases,
            check_releases,
            mark_releases_seen,
            explain_repo,
            summarize_release,
            cancel_reading,
            notify,
            next_notice,
            open_notice,
            set_tray
        ])
        .run(context)
        .expect("falha ao iniciar o aplicativo");
}

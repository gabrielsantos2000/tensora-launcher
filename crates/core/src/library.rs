//! Clonagem e biblioteca local.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use serde::{Deserialize, Serialize};
use tensora_domain::{CloneProgress, Project, UpdateStatus, split_full_name};
use tensora_storage::NewProject;

use crate::{
    AppError, Launcher, Reward,
    editors::{self, Editor},
};

const PARENT_KEY: &str = "clone_parent";
const EDITOR_KEY: &str = "editor";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloneRequest {
    pub full_name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    /// Pasta escolhida pelo usuário; o projeto vai para uma subpasta nova.
    pub parent: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItem {
    #[serde(flatten)]
    pub project: Project,
    pub exists: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorChoice {
    pub installed: Vec<Editor>,
    pub selected: Option<&'static str>,
}

/// Clonagens em andamento, por `dono/nome`.
#[derive(Clone, Default)]
pub(crate) struct ActiveClones(Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>);

pub(crate) struct ActiveClone {
    all: ActiveClones,
    name: String,
    pub(crate) cancelled: Arc<AtomicBool>,
}

impl ActiveClones {
    pub(crate) fn start(&self, name: &str) -> Result<ActiveClone, AppError> {
        let mut map = self.0.lock().unwrap();
        if map.contains_key(name) {
            return Err(AppError::AlreadyCloning);
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        map.insert(name.to_owned(), cancelled.clone());
        Ok(ActiveClone {
            all: self.clone(),
            name: name.to_owned(),
            cancelled,
        })
    }
}

impl Drop for ActiveClone {
    fn drop(&mut self) {
        self.all.0.lock().unwrap().remove(&self.name);
    }
}

pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(AppError::unexpected)?
}

pub(crate) fn github_url(full_name: &str) -> String {
    format!("https://github.com/{full_name}.git")
}

fn folder_size(path: &Path) -> std::io::Result<u64> {
    let mut total = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let meta = entry.metadata()?; // não segue links simbólicos
        total += if meta.is_dir() {
            folder_size(&entry.path())?
        } else {
            meta.len()
        };
    }
    Ok(total)
}

impl<A> Launcher<A> {
    pub async fn clone_project(
        &self,
        request: CloneRequest,
        now: i64,
        on_progress: impl FnMut(CloneProgress) + Send + 'static,
    ) -> Result<Reward, AppError> {
        split_full_name(&request.full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        let url = github_url(&request.full_name);
        self.clone_from(url, request, now, on_progress).await?;
        Ok(self.reward_clone(now).await)
    }

    async fn clone_from(
        &self,
        url: String,
        request: CloneRequest,
        now: i64,
        mut on_progress: impl FnMut(CloneProgress) + Send + 'static,
    ) -> Result<Project, AppError> {
        let (_, name) = split_full_name(&request.full_name)
            .ok_or_else(|| AppError::unexpected("nome de repositório inválido"))?;
        let parent = PathBuf::from(&request.parent);
        if !parent.is_absolute() || !parent.is_dir() {
            return Err(AppError::ParentMissing);
        }
        let target = parent.join(name);
        let path = target
            .to_str()
            .ok_or_else(|| AppError::unexpected("caminho não é UTF-8"))?
            .to_owned();

        let active = self.active.start(&request.full_name)?;
        // A primeira pasta escolhida vira a pasta base; depois, só os Ajustes mudam isso.
        if self.clone_parent().await?.is_none() {
            self.set_clone_parent(&request.parent).await?;
        }
        // `active` vai junto: a clonagem só sai da lista quando a thread termina.
        blocking(move || {
            Ok(tensora_git::clone(
                &url,
                &target,
                &active.cancelled,
                &mut on_progress,
            )?)
        })
        .await?;

        let project = NewProject {
            full_name: request.full_name,
            description: request.description,
            language: request.language,
            path,
            cloned_at: now,
        };
        Ok(self.storage.project_add(&project).await?)
    }

    pub fn cancel_clone(&self, full_name: &str) {
        if let Some(flag) = self.active.0.lock().unwrap().get(full_name) {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub async fn library(&self) -> Result<Vec<LibraryItem>, AppError> {
        let projects = self.storage.projects().await?;
        Ok(projects
            .into_iter()
            .map(|project| LibraryItem {
                exists: Path::new(&project.path).is_dir(),
                project,
            })
            .collect())
    }

    /// Caminho do projeto, só se a pasta ainda for o repositório que clonamos.
    pub async fn project_path(&self, id: i64) -> Result<PathBuf, AppError> {
        let project = self.storage.project(id).await?;
        self.verify(project, github_url)
    }

    fn verify(&self, project: Project, url: fn(&str) -> String) -> Result<PathBuf, AppError> {
        let path = PathBuf::from(project.path);
        if tensora_git::origin_url(&path).as_deref() != Some(&url(&project.full_name)) {
            return Err(AppError::FolderChanged);
        }
        Ok(path)
    }

    pub async fn project_size(&self, id: i64) -> Result<u64, AppError> {
        let path = self.project_path(id).await?;
        blocking(move || folder_size(&path).map_err(AppError::unexpected)).await
    }

    pub async fn check_update(&self, id: i64) -> Result<UpdateStatus, AppError> {
        let path = self.project_path(id).await?;
        blocking(move || Ok(tensora_git::check(&path)?)).await
    }

    pub async fn update_project(&self, id: i64) -> Result<(), AppError> {
        let path = self.project_path(id).await?;
        blocking(move || Ok(tensora_git::update(&path)?)).await
    }

    pub async fn mark_used(&self, id: i64, now: i64) -> Result<(), AppError> {
        Ok(self.storage.project_used(id, now).await?)
    }

    /// Tira da biblioteca. Os arquivos ficam onde estão.
    pub async fn forget_project(&self, id: i64) -> Result<(), AppError> {
        Ok(self.storage.project_remove(id).await?)
    }

    /// Move a pasta para a Lixeira e tira o projeto da biblioteca.
    pub async fn trash_project(&self, id: i64) -> Result<(), AppError> {
        let path = self.project_path(id).await?;
        blocking(move || trash::delete(&path).map_err(AppError::unexpected)).await?;
        self.forget_project(id).await
    }

    pub async fn clone_parent(&self) -> Result<Option<String>, AppError> {
        let parent = self.storage.setting(PARENT_KEY).await?;
        Ok(parent.filter(|p| Path::new(p).is_dir()))
    }

    pub async fn set_clone_parent(&self, parent: &str) -> Result<(), AppError> {
        let path = Path::new(parent);
        if !path.is_absolute() || !path.is_dir() {
            return Err(AppError::ParentMissing);
        }
        Ok(self.storage.setting_put(PARENT_KEY, parent).await?)
    }

    pub async fn editors(&self) -> Result<EditorChoice, AppError> {
        let saved = self.storage.setting(EDITOR_KEY).await?;
        let installed = editors::installed();
        let selected = installed
            .iter()
            .find(|e| Some(e.id) == saved.as_deref())
            .or(installed.first())
            .map(|e| e.id);
        Ok(EditorChoice {
            installed,
            selected,
        })
    }

    pub async fn choose_editor(&self, id: &str) -> Result<(), AppError> {
        if !editors::installed().iter().any(|e| e.id == id) {
            return Err(AppError::EditorMissing);
        }
        Ok(self.storage.setting_put(EDITOR_KEY, id).await?)
    }

    pub async fn open_in_editor(&self, id: i64, now: i64) -> Result<Reward, AppError> {
        let project = self.storage.project(id).await?;
        let path = self.project_path(id).await?;
        let choice = self.editors().await?;
        let editor = choice
            .installed
            .into_iter()
            .find(|e| Some(e.id) == choice.selected)
            .ok_or(AppError::EditorMissing)?;
        editors::open(editor, &path).map_err(AppError::unexpected)?;
        self.mark_used(id, now).await?;
        Ok(self.reward_open(&project, now).await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::launcher_in;

    fn request(full_name: &str, parent: &Path) -> CloneRequest {
        CloneRequest {
            full_name: full_name.into(),
            description: None,
            language: None,
            parent: parent.to_str().unwrap().into(),
        }
    }

    #[tokio::test]
    async fn falha_ao_clonar_nao_entra_na_biblioteca() {
        let dir = tempfile::tempdir().unwrap();
        let app = launcher_in(dir.path()).await;
        let bad_url = dir.path().join("nada").to_str().unwrap().to_owned();
        let result = app
            .clone_from(bad_url, request("a/b", dir.path()), 1, |_| {})
            .await;
        assert!(result.is_err());
        assert!(app.library().await.unwrap().is_empty());
        assert!(!dir.path().join("b").exists());
        // A clonagem saiu da lista, então dá para tentar de novo.
        assert!(app.active.start("a/b").is_ok());
        assert!(app.clone_parent().await.unwrap().is_some());
    }

    #[tokio::test]
    async fn clonar_em_outra_pasta_nao_muda_a_pasta_base() {
        let dir = tempfile::tempdir().unwrap();
        let app = launcher_in(dir.path()).await;
        let base = dir.path().join("base");
        fs::create_dir(&base).unwrap();
        let base = base.to_str().unwrap();
        app.set_clone_parent(base).await.unwrap();
        let bad_url = dir.path().join("nada").to_str().unwrap().to_owned();
        let _ = app
            .clone_from(bad_url, request("a/b", dir.path()), 1, |_| {})
            .await;
        assert_eq!(app.clone_parent().await.unwrap().as_deref(), Some(base));
        assert_eq!(
            app.set_clone_parent("relativa").await,
            Err(AppError::ParentMissing)
        );
    }

    #[tokio::test]
    async fn recusa_destino_e_nome_invalidos() {
        let dir = tempfile::tempdir().unwrap();
        let app = launcher_in(dir.path()).await;
        let missing = request("a/b", &dir.path().join("x"));
        assert_eq!(
            app.clone_project(missing, 1, |_| {}).await,
            Err(AppError::ParentMissing)
        );
        assert!(
            app.clone_project(request("a/..", dir.path()), 1, |_| {})
                .await
                .is_err()
        );
        let _running = app.active.start("a/b").unwrap();
        let twice = app
            .clone_project(request("a/b", dir.path()), 1, |_| {})
            .await;
        assert_eq!(twice, Err(AppError::AlreadyCloning));
    }

    #[tokio::test]
    async fn nao_apaga_pasta_que_deixou_de_ser_o_projeto() {
        let dir = tempfile::tempdir().unwrap();
        let app = launcher_in(dir.path()).await;
        fs::write(dir.path().join("importante.txt"), "x").unwrap();
        let project = NewProject {
            full_name: "a/b".into(),
            description: None,
            language: None,
            path: dir.path().to_str().unwrap().into(),
            cloned_at: 1,
        };
        let id = app.storage.project_add(&project).await.unwrap().id;
        assert_eq!(app.trash_project(id).await, Err(AppError::FolderChanged));
        assert!(dir.path().join("importante.txt").exists());
        app.forget_project(id).await.unwrap();
        assert!(dir.path().join("importante.txt").exists());
    }
}

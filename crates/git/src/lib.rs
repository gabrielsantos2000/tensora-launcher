//! Clonagem e atualização. A libgit2 não executa hooks nem scripts do repositório.

use std::{
    cell::RefCell,
    fs, io,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use git2::{
    Branch, CheckoutNotificationType, Direction, ErrorClass, FetchOptions, RemoteCallbacks,
    Repository, StatusOptions,
    build::{CheckoutBuilder, RepoBuilder},
};
use tensora_domain::{CloneProgress, UpdateStatus};

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("a pasta já existe")]
    FolderExists,
    #[error("cancelado")]
    Cancelled,
    #[error("sem conexão")]
    Offline,
    #[error("há alterações locais")]
    LocalChanges,
    #[error("o histórico local divergiu")]
    Diverged,
    #[error(transparent)]
    Git(git2::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl From<git2::Error> for GitError {
    fn from(error: git2::Error) -> Self {
        match error.class() {
            ErrorClass::Net | ErrorClass::Http => Self::Offline,
            _ => Self::Git(error),
        }
    }
}

/// Clona o histórico completo em uma pasta nova. Em caso de falha, remove só a pasta que esta função criou.
pub fn clone(
    url: &str,
    target: &Path,
    cancelled: &AtomicBool,
    on_progress: &mut dyn FnMut(CloneProgress),
) -> Result<(), GitError> {
    clone_new(url, target, false, cancelled, on_progress)
}

/// Baixa só o último commit, com os arquivos byte a byte como estão no repositório.
pub fn snapshot(
    url: &str,
    target: &Path,
    cancelled: &AtomicBool,
    on_progress: &mut dyn FnMut(CloneProgress),
) -> Result<(), GitError> {
    clone_new(url, target, true, cancelled, on_progress)
}

fn clone_new(
    url: &str,
    target: &Path,
    snapshot: bool,
    cancelled: &AtomicBool,
    on_progress: &mut dyn FnMut(CloneProgress),
) -> Result<(), GitError> {
    // create_dir falha se já existir, então nunca escrevemos na pasta de outra pessoa.
    fs::create_dir(target).map_err(|error| match error.kind() {
        io::ErrorKind::AlreadyExists => GitError::FolderExists,
        _ => GitError::Io(error),
    })?;
    let result = clone_into(url, target, snapshot, cancelled, on_progress);
    if result.is_err() {
        let _ = fs::remove_dir_all(target);
    }
    if cancelled.load(Ordering::Relaxed) && result.is_err() {
        return Err(GitError::Cancelled);
    }
    result
}

fn clone_into(
    url: &str,
    target: &Path,
    snapshot: bool,
    cancelled: &AtomicBool,
    on_progress: &mut dyn FnMut(CloneProgress),
) -> Result<(), GitError> {
    let running = || !cancelled.load(Ordering::Relaxed);
    let report = RefCell::new(on_progress);
    (report.borrow_mut())(CloneProgress::Connecting);

    let mut callbacks = RemoteCallbacks::new();
    callbacks.sideband_progress(|_| running());
    callbacks.transfer_progress(|p| {
        (report.borrow_mut())(CloneProgress::Receiving {
            done: p.received_objects(),
            total: p.total_objects(),
            bytes: p.received_bytes(),
        });
        running()
    });
    let mut fetch = FetchOptions::new();
    fetch.remote_callbacks(callbacks);
    // O transporte local, usado nos testes, não aceita clonagem rasa.
    if snapshot && url.starts_with("https://") {
        fetch.depth(1);
    }

    let mut checkout = CheckoutBuilder::new();
    checkout.safe();
    checkout.progress(|_, done, total| {
        (report.borrow_mut())(CloneProgress::Writing { done, total });
    });
    checkout.notify_on(CheckoutNotificationType::UPDATED);
    checkout.notify(|_, _, _, _, _| running());

    RepoBuilder::new()
        .fetch_options(fetch)
        .with_checkout(checkout)
        .remote_create(move |repo, name, url| {
            // Sem isto, arquivos em caminhos longos falham no Windows.
            repo.config()?.set_bool("core.longpaths", true)?;
            if snapshot {
                // Trocar o fim de linha quebraria scripts e mudaria os hashes.
                repo.config()?.set_bool("core.autocrlf", false)?;
            }
            repo.remote(name, url)
        })
        .clone(url, target)?;
    // O pedido pode chegar depois da última chance de a libgit2 perceber.
    if running() {
        Ok(())
    } else {
        Err(GitError::Cancelled)
    }
}

/// Commit para o qual o ramo padrão aponta no servidor.
pub fn remote_head(url: &str) -> Result<String, GitError> {
    let mut remote = git2::Remote::create_detached(url)?;
    let connection = remote.connect_auth(Direction::Fetch, None, None)?;
    let head = connection
        .list()?
        .iter()
        .find(|h| h.name() == "HEAD")
        .map(|h| h.oid());
    head.map(|oid| oid.to_string())
        .ok_or_else(|| GitError::Git(git2::Error::from_str("repositório vazio")))
}

pub fn head_commit(path: &Path) -> Option<String> {
    let repo = Repository::open(path).ok()?;
    Some(repo.head().ok()?.peel_to_commit().ok()?.id().to_string())
}

pub fn last_commit_time(path: &Path) -> Option<i64> {
    let repo = Repository::open(path).ok()?;
    Some(repo.head().ok()?.peel_to_commit().ok()?.time().seconds())
}

/// Cria um commit com tudo o que há na pasta. Só para testes de outros crates.
#[doc(hidden)]
pub fn commit_all(path: &Path) -> Result<(), git2::Error> {
    let repo = Repository::init(path)?;
    repo.config()?.set_bool("core.autocrlf", false)?;
    let mut index = repo.index()?;
    index.add_all(["*"], git2::IndexAddOption::DEFAULT, None)?;
    index.write()?;
    let tree = repo.find_tree(index.write_tree()?)?;
    let author = git2::Signature::now("Teste", "teste@example.com")?;
    let parent = repo.head().ok().map(|h| h.peel_to_commit()).transpose()?;
    let parents: Vec<_> = parent.iter().collect();
    repo.commit(Some("HEAD"), &author, &author, "teste", &tree, &parents)?;
    Ok(())
}

pub fn origin_url(path: &Path) -> Option<String> {
    let repo = Repository::open(path).ok()?;
    let remote = repo.find_remote("origin").ok()?;
    remote.url().ok().map(str::to_owned)
}

/// Nome do ramo atual, se ele acompanhar um ramo de mesmo nome em `origin`.
fn tracked_branch(repo: &Repository) -> Option<String> {
    let head = repo.head().ok().filter(|h| h.is_branch())?;
    let branch = Branch::wrap(head);
    let upstream = branch.upstream().ok()?;
    let name = upstream.name().ok()?.strip_prefix("origin/")?.to_owned();
    Some(name)
}

/// Consulta o servidor sem baixar nem alterar nada.
pub fn check(path: &Path) -> Result<UpdateStatus, GitError> {
    let repo = Repository::open(path)?;
    let Some(branch) = tracked_branch(&repo) else {
        return Ok(UpdateStatus::Unknown);
    };
    let mut remote = repo.find_remote("origin")?;
    let connection = remote.connect_auth(Direction::Fetch, None, None)?;
    let wanted = format!("refs/heads/{branch}");
    let Some(latest) = connection
        .list()?
        .iter()
        .find(|h| h.name() == wanted)
        .map(|h| h.oid())
    else {
        return Ok(UpdateStatus::Unknown);
    };
    let local = repo.head()?.peel_to_commit()?.id();
    // Se o commit remoto ainda não existe aqui, a comparação falha: há novidade.
    let has_latest = local == latest || repo.graph_descendant_of(local, latest).unwrap_or(false);
    Ok(if has_latest {
        UpdateStatus::UpToDate
    } else {
        UpdateStatus::Available
    })
}

/// Avança para o commit mais novo, só quando nada do usuário pode ser perdido.
pub fn update(path: &Path) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let mut options = StatusOptions::new();
    options.include_untracked(false).include_ignored(false);
    if !repo.statuses(Some(&mut options))?.is_empty() {
        return Err(GitError::LocalChanges);
    }
    let Some(branch) = tracked_branch(&repo) else {
        return Err(GitError::Diverged);
    };
    repo.find_remote("origin")?.fetch(&[&branch], None, None)?;
    let latest = repo.find_reference(&format!("refs/remotes/origin/{branch}"))?;
    let latest = repo.reference_to_annotated_commit(&latest)?;
    let (analysis, _) = repo.merge_analysis(&[&latest])?;
    if analysis.is_up_to_date() {
        return Ok(());
    }
    if !analysis.is_fast_forward() {
        return Err(GitError::Diverged);
    }
    let commit = repo.find_object(latest.id(), None)?;
    // "safe" recusa sobrescrever arquivos novos que o usuário tenha criado.
    repo.checkout_tree(&commit, Some(CheckoutBuilder::new().safe()))
        .map_err(|error| match error.code() {
            git2::ErrorCode::Conflict => GitError::LocalChanges,
            _ => error.into(),
        })?;
    repo.head()?.set_target(latest.id(), "tensora: atualizar")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use git2::Signature;
    use tempfile::TempDir;

    use super::*;

    struct Setup {
        _dir: TempDir,
        origin: PathBuf,
        copy: PathBuf,
    }

    fn commit(repo: &Path, file: &str, text: &str) {
        fs::write(repo.join(file), text).unwrap();
        let repo = Repository::open(repo).unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new(file)).unwrap();
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let author = Signature::now("Teste", "teste@example.com").unwrap();
        let parent = repo.head().ok().map(|h| h.peel_to_commit().unwrap());
        repo.commit(
            Some("HEAD"),
            &author,
            &author,
            "c",
            &tree,
            &parent.iter().collect::<Vec<_>>(),
        )
        .unwrap();
    }

    fn setup() -> Setup {
        let dir = TempDir::new().unwrap();
        let (origin, copy) = (dir.path().join("origin"), dir.path().join("copy"));
        Repository::init(&origin).unwrap();
        commit(&origin, "a.txt", "1");
        Setup {
            _dir: dir,
            origin,
            copy,
        }
    }

    fn run_clone(s: &Setup) -> Result<(), GitError> {
        clone(
            s.origin.to_str().unwrap(),
            &s.copy,
            &AtomicBool::new(false),
            &mut |_| {},
        )
    }

    #[test]
    fn clona_e_detecta_atualizacao() {
        let s = setup();
        run_clone(&s).unwrap();
        assert_eq!(fs::read_to_string(s.copy.join("a.txt")).unwrap(), "1");
        assert_eq!(check(&s.copy).unwrap(), UpdateStatus::UpToDate);

        commit(&s.origin, "a.txt", "2");
        assert_eq!(check(&s.copy).unwrap(), UpdateStatus::Available);
        update(&s.copy).unwrap();
        assert_eq!(fs::read_to_string(s.copy.join("a.txt")).unwrap(), "2");
        assert_eq!(check(&s.copy).unwrap(), UpdateStatus::UpToDate);
    }

    #[test]
    fn commit_do_servidor_e_repositorio_vazio() {
        let s = setup();
        let head = remote_head(s.origin.to_str().unwrap()).unwrap();
        assert_eq!(Some(head), head_commit(&s.origin));
        Repository::init(&s.copy).unwrap();
        assert!(remote_head(s.copy.to_str().unwrap()).is_err());
    }

    #[test]
    fn nao_toca_em_pasta_existente() {
        let s = setup();
        fs::create_dir(&s.copy).unwrap();
        fs::write(s.copy.join("meu.txt"), "x").unwrap();
        assert!(matches!(run_clone(&s), Err(GitError::FolderExists)));
        assert_eq!(fs::read_to_string(s.copy.join("meu.txt")).unwrap(), "x");
    }

    #[test]
    fn cancelar_ou_falhar_remove_a_pasta_criada() {
        let s = setup();
        let flag = AtomicBool::new(false);
        // Cancela já durante a escrita, quando os objetos (somente leitura) existem no disco.
        let result = clone(s.origin.to_str().unwrap(), &s.copy, &flag, &mut |p| {
            if !matches!(p, CloneProgress::Connecting) {
                flag.store(true, Ordering::Relaxed);
            }
        });
        assert!(matches!(result, Err(GitError::Cancelled)), "{result:?}");
        assert!(!s.copy.exists());

        let missing = s.origin.join("nada");
        assert!(
            clone(
                missing.to_str().unwrap(),
                &s.copy,
                &AtomicBool::new(false),
                &mut |_| {}
            )
            .is_err()
        );
        assert!(!s.copy.exists());
    }

    #[test]
    fn atualizar_preserva_trabalho_local() {
        let s = setup();
        run_clone(&s).unwrap();
        commit(&s.origin, "novo.txt", "remoto");

        fs::write(s.copy.join("a.txt"), "editado").unwrap();
        assert!(matches!(update(&s.copy), Err(GitError::LocalChanges)));
        assert_eq!(fs::read_to_string(s.copy.join("a.txt")).unwrap(), "editado");

        fs::write(s.copy.join("a.txt"), "1").unwrap();
        fs::write(s.copy.join("novo.txt"), "meu").unwrap();
        assert!(matches!(update(&s.copy), Err(GitError::LocalChanges)));
        assert_eq!(fs::read_to_string(s.copy.join("novo.txt")).unwrap(), "meu");
        fs::remove_file(s.copy.join("novo.txt")).unwrap();

        commit(&s.copy, "local.txt", "meu");
        assert!(matches!(update(&s.copy), Err(GitError::Diverged)));
        assert!(s.copy.join("local.txt").exists());
    }
}

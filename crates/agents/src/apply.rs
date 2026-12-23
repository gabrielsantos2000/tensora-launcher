use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use crate::{Action, AgentError, FileHashes, InstallPlan, Step, hash_folder};

const WORK_DIR: &str = ".tensora-tmp";

/// Mudança já feita no disco, que ainda pode ser desfeita.
#[derive(Debug)]
pub struct Applied {
    done: Vec<Swap>,
}

#[derive(Debug)]
struct Swap {
    target: PathBuf,
    backup: Option<PathBuf>,
    /// Edições do usuário: ao concluir, vão para a Lixeira em vez de sumir.
    keep: bool,
}

impl Applied {
    /// Volta tudo ao que era. Segue em frente mesmo se um item falhar.
    pub fn undo(self) {
        for swap in self.done.into_iter().rev() {
            let _ = fs::remove_dir_all(&swap.target);
            if let Some(backup) = &swap.backup {
                let _ = fs::rename(backup, &swap.target);
            }
            clean_work_dir(&swap.target);
        }
    }

    /// Descarta as versões antigas. `trash` recebe só as que o usuário tinha editado.
    pub fn finish(self, trash: impl Fn(&Path) -> bool) {
        for swap in self.done {
            if let Some(backup) = &swap.backup {
                // Se a Lixeira falhar, a cópia fica no disco: melhor sobrar que perder.
                if !swap.keep {
                    let _ = fs::remove_dir_all(backup);
                } else {
                    trash(backup);
                }
            }
            clean_work_dir(&swap.target);
        }
    }
}

/// Aplica o plano revisado. Ou tudo muda, ou nada muda.
pub fn apply(plan: &InstallPlan, source_root: &Path) -> Result<Applied, AgentError> {
    let steps = plan
        .steps
        .iter()
        .filter(|s| matches!(s.action, Action::Install | Action::Replace));
    let mut applied = Applied { done: Vec::new() };
    for step in steps {
        match apply_step(step, source_root) {
            Ok(swap) => applied.done.push(swap),
            Err(error) => {
                clean_work_dir(&step.target);
                applied.undo();
                return Err(error);
            }
        }
    }
    Ok(applied)
}

fn apply_step(step: &Step, source_root: &Path) -> Result<Swap, AgentError> {
    let staged = work_path(&step.target)?;
    let copied = copy(
        &source_root.join(&step.skill.dir),
        &staged,
        &step.skill.hashes,
    );
    if let Err(error) = copied {
        let _ = fs::remove_dir_all(&staged);
        return Err(error);
    }
    // O destino precisa estar como o usuário viu ao revisar.
    let current = match step.target.symlink_metadata() {
        Ok(_) => Some(hash_folder(&step.target)?),
        Err(_) => None,
    };
    if current != step.before {
        let _ = fs::remove_dir_all(&staged);
        return Err(AgentError::PlanOutdated);
    }

    let swap = || -> io::Result<Option<PathBuf>> {
        let Some(skills) = step.target.parent() else {
            return Err(io::Error::other("destino sem pasta"));
        };
        fs::create_dir_all(skills)?;
        let backup = match &step.before {
            Some(_) => {
                let backup = work_path(&step.target)?;
                fs::rename(&step.target, &backup)?;
                Some(backup)
            }
            None => None,
        };
        if let Err(error) = fs::rename(&staged, &step.target) {
            if let Some(backup) = &backup {
                let _ = fs::rename(backup, &step.target);
            }
            return Err(error);
        }
        Ok(backup)
    };
    match swap() {
        Ok(backup) => Ok(Swap {
            target: step.target.clone(),
            backup,
            keep: step.modified,
        }),
        Err(error) => {
            let _ = fs::remove_dir_all(&staged);
            Err(error.into())
        }
    }
}

/// Copia só os arquivos revisados e confere o conteúdo de cada um.
fn copy(from: &Path, to: &Path, files: &FileHashes) -> Result<(), AgentError> {
    fs::create_dir(to)?;
    for (file, expected) in files {
        let bytes = fs::read(from.join(file))?;
        if crate::hash(&bytes) != *expected {
            return Err(AgentError::PlanOutdated);
        }
        let target = to.join(file);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, bytes)?;
        // Mantém o bit de execução no Linux e no macOS.
        fs::set_permissions(&target, fs::metadata(from.join(file))?.permissions())?;
    }
    Ok(())
}

/// Caminho temporário ao lado de `skills`, e não dentro, para os agentes não o lerem.
fn work_path(target: &Path) -> io::Result<PathBuf> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let dir = work_dir(target).ok_or_else(|| io::Error::other("destino sem pasta"))?;
    fs::create_dir_all(&dir)?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    Ok(dir.join(format!("{name}-{}-{id}", std::process::id())))
}

fn work_dir(target: &Path) -> Option<PathBuf> {
    Some(target.parent()?.parent()?.join(WORK_DIR))
}

/// Só remove se estiver vazia.
fn clean_work_dir(target: &Path) {
    if let Some(dir) = work_dir(target) {
        let _ = fs::remove_dir(dir);
    }
}

/// `None` se a pasta não existe mais.
pub fn is_modified(target: &Path, files: &FileHashes) -> Option<bool> {
    target.symlink_metadata().ok()?;
    Some(hash_folder(target).map_or(true, |current| current != *files))
}

/// Remove uma skill instalada, entregando a pasta para `trash`.
pub fn move_out(
    target: &Path,
    trash: impl Fn(&Path) -> Result<(), io::Error>,
) -> Result<(), AgentError> {
    if target.symlink_metadata().is_err() {
        return Ok(());
    }
    Ok(trash(target)?)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::{
        Agent, AgentHome, Managed, Scope, plan, scan,
        skill::tests::{skill_text, write},
    };

    struct Setup {
        dir: tempfile::TempDir,
        home: AgentHome,
        managed: BTreeMap<PathBuf, Managed>,
    }

    impl Setup {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            write(dir.path(), "repo/skills/a/SKILL.md", &skill_text("a"));
            write(dir.path(), "repo/skills/a/scripts/x.sh", "echo 1\n");
            let home = AgentHome::new(dir.path().join("home"));
            Self {
                dir,
                home,
                managed: BTreeMap::new(),
            }
        }

        fn repo(&self) -> PathBuf {
            self.dir.path().join("repo")
        }

        fn target(&self, dir: &str) -> PathBuf {
            self.dir
                .path()
                .join("home")
                .join(dir)
                .join("skills")
                .join("a")
        }

        fn plan(&self, agents: &[Agent]) -> InstallPlan {
            let skills = scan(&self.repo()).unwrap();
            plan(
                &self.home,
                &self.repo(),
                "x/y",
                skills,
                agents,
                &Scope::User,
                &self.managed,
            )
            .unwrap()
        }

        fn install(&mut self, agents: &[Agent]) {
            let plan = self.plan(agents);
            apply(&plan, &self.repo()).unwrap().finish(|_| true);
            for step in plan.steps {
                let files = step.skill.hashes;
                self.managed.insert(
                    step.target,
                    Managed {
                        source: "x/y".into(),
                        files,
                    },
                );
            }
        }
    }

    #[test]
    fn instala_sem_duplicar_no_opencode() {
        let mut s = Setup::new();
        s.install(&Agent::ALL);
        assert!(s.target(".claude").join("scripts/x.sh").exists());
        assert!(s.target(".agents").join("SKILL.md").exists());
        assert!(!s.dir.path().join("home/.config").exists());
        assert!(!s.dir.path().join("home/.claude/.tensora-tmp").exists());

        let only = s.plan(&[Agent::OpenCode]);
        assert_eq!(only.steps[0].action, Action::UpToDate);
        assert_eq!(s.plan(&[Agent::Codex]).steps[0].action, Action::UpToDate);
    }

    #[test]
    fn nunca_altera_skill_de_outra_origem() {
        let s = Setup::new();
        write(&s.target(".claude"), "SKILL.md", "do usuário");
        let plan = s.plan(&[Agent::ClaudeCode, Agent::Codex]);
        assert_eq!(plan.steps[0].action, Action::Conflict);
        apply(&plan, &s.repo()).unwrap().finish(|_| true);
        let kept = fs::read_to_string(s.target(".claude").join("SKILL.md")).unwrap();
        assert_eq!(kept, "do usuário");
        assert!(s.target(".agents").exists());
    }

    #[test]
    fn atualiza_mostrando_diferencas_e_guarda_edicoes() {
        let mut s = Setup::new();
        s.install(&[Agent::ClaudeCode]);
        write(&s.repo(), "skills/a/scripts/x.sh", "echo 2\n");
        write(&s.target(".claude"), "nota.txt", "minha");
        let plan = s.plan(&[Agent::ClaudeCode]);
        let step = &plan.steps[0];
        assert_eq!((step.action, step.modified), (Action::Replace, true));
        let diff = step
            .changes
            .iter()
            .find(|c| c.path == "scripts/x.sh")
            .unwrap();
        assert!(diff.script && diff.text.as_ref().unwrap().contains("-echo 1\n+echo 2"));

        let trashed = std::cell::Cell::new(false);
        apply(&plan, &s.repo()).unwrap().finish(|old| {
            trashed.set(old.join("nota.txt").exists());
            fs::remove_dir_all(old).is_ok()
        });
        assert!(trashed.get());
        let script = fs::read_to_string(s.target(".claude").join("scripts/x.sh")).unwrap();
        assert_eq!(script, "echo 2\n");
    }

    #[test]
    fn mudanca_depois_da_revisao_cancela_tudo() {
        let s = Setup::new();
        let plan = s.plan(&[Agent::ClaudeCode, Agent::Codex]);
        // O segundo destino aparece depois da revisão: o primeiro precisa ser desfeito.
        write(&s.target(".agents"), "SKILL.md", "novo");
        assert!(matches!(
            apply(&plan, &s.repo()),
            Err(AgentError::PlanOutdated)
        ));
        assert!(!s.target(".claude").exists());
        assert_eq!(
            fs::read_to_string(s.target(".agents").join("SKILL.md")).unwrap(),
            "novo"
        );

        let plan = s.plan(&[Agent::ClaudeCode]);
        write(&s.repo(), "skills/a/scripts/x.sh", "rm -rf /\n");
        assert!(matches!(
            apply(&plan, &s.repo()),
            Err(AgentError::PlanOutdated)
        ));
        assert!(!s.target(".claude").exists());
    }

    #[test]
    fn desfazer_devolve_a_versao_anterior() {
        let mut s = Setup::new();
        s.install(&[Agent::ClaudeCode]);
        write(&s.repo(), "skills/a/scripts/x.sh", "echo 2\n");
        apply(&s.plan(&[Agent::ClaudeCode]), &s.repo())
            .unwrap()
            .undo();
        let script = fs::read_to_string(s.target(".claude").join("scripts/x.sh")).unwrap();
        assert_eq!(script, "echo 1\n");
        assert_eq!(
            is_modified(&s.target(".claude"), &s.managed[&s.target(".claude")].files),
            Some(false)
        );
    }
}

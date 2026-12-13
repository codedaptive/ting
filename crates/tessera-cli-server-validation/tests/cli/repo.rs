//! `Repo`, the one-commit git repository fixture of tests/cli's serve tests; tests/validation includes this file by
//! path for its server tests.

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// A canonical temp dir holding a one-commit git repository at `repo/`, removed on drop.
pub(crate) struct Repo {
    pub(crate) dir: PathBuf,
}

impl Repo {
    pub(crate) fn new(tag: &str) -> Repo {
        let raw = std::env::temp_dir().join(format!("ccting-cli-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raw);
        std::fs::create_dir_all(raw.join("repo/src/app")).unwrap();
        let dir = std::fs::canonicalize(&raw).unwrap();
        std::fs::write(dir.join("repo/src/app/a.ts"), "export const a = 1;\n").unwrap();
        for a in [
            &["init", "-q"][..],
            &["add", "-A"],
            &["commit", "-q", "-m", "init"],
        ] {
            let ok = Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(a)
                .current_dir(dir.join("repo"))
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success();
            assert!(ok);
        }
        Repo { dir }
    }
    pub(crate) fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const GIT_LIMIT: Duration = Duration::from_secs(60);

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
        for args in [
            &["init", "-q"][..],
            &["add", "-A"],
            &["commit", "-q", "-m", "init"],
        ] {
            let mut command = Command::new("git");
            command
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .current_dir(dir.join("repo"))
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE");
            let output =
                crate::bounded_child::bounded_run(&mut command, None, GIT_LIMIT, &mut String::new)
                    .unwrap_or_else(|evidence| panic!("{evidence}"));
            assert!(
                output.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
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

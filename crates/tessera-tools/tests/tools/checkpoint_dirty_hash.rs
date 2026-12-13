use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use tool_support::checkpoint::{format_checkpoint_text, read_checkpoint};
use ccvcslib::{GitEnvPolicy, GitVcs};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Repo(PathBuf);

impl Repo {
    fn new() -> Self {
        Self::with_suffix("")
    }

    fn with_suffix(suffix: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "checkpoint-dirty-{}-{}{suffix}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        let repo = Self(path.canonicalize().unwrap());
        repo.git(&["init", "-q"]);
        repo.git(&["config", "user.name", "Test"]);
        repo.git(&["config", "user.email", "test@example.invalid"]);
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(&self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args([
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn write(&self, path: &str, content: &str) {
        std::fs::write(self.0.join(path), content).unwrap();
    }

    fn commit(&self) -> String {
        self.git(&["add", "."]);
        self.git(&["commit", "-qm", "initial"]);
        self.git(&["rev-parse", "HEAD"])
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[cfg(unix)]
struct Link(PathBuf);

#[cfg(unix)]
impl Drop for Link {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).unwrap();
    }
}

fn footer(root: &Path) -> String {
    let vcs = GitVcs {
        policy: GitEnvPolicy::Lifecycle,
    };
    format_checkpoint_text(&read_checkpoint(root, &vcs, || Some(0)))
}

mod paths;
use paths::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_dirty_tracked_deleted_and_untracked_files_match_footer,
        zit_subproject_hashes_only_top_relative_paths,
        zit_a_repository_whose_folder_name_ends_in_a_space_hashes_its_changes,
        #[cfg(unix)]
        zit_a_root_reached_through_an_in_repo_symlink_hashes_the_real_paths,
        #[cfg(unix)]
        zit_a_root_spelled_through_a_link_to_the_top_hashes_as_the_top,
    );
}

// codechi:test rit
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use tool_support::checkpoint::{format_checkpoint_text, read_checkpoint};
use vcs::{GitEnvPolicy, GitVcs};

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

#[test]
fn zit_dirty_tracked_deleted_and_untracked_files_match_footer() {
    let repo = Repo::new();
    repo.write("modified.txt", "old\n");
    repo.write("deleted.txt", "old\n");
    let head = repo.commit();
    repo.write("modified.txt", "hello\n");
    std::fs::remove_file(repo.0.join("deleted.txt")).unwrap();
    repo.write("added.txt", "world\n");
    // Input: added.txt\0cc628ccd10742baea8241c5924df992b5c019f71\ndeleted.txt\00000000000000000000000000000000000000000\nmodified.txt\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0), format!("Checkpoint: head={head} dirty=52bdf03c99e0e46b0fddbef85ece2b47af63a14cfb6606820d36ba699b7936a5 pending=0 fresh=yes"));
}

#[test]
fn zit_subproject_hashes_only_top_relative_paths() {
    let repo = Repo::new();
    std::fs::create_dir(repo.0.join("sub")).unwrap();
    repo.write("sub/tracked.txt", "old\n");
    repo.write("outside.txt", "old\n");
    let head = repo.commit();
    repo.write("sub/tracked.txt", "hello\n");
    repo.write("outside.txt", "world\n");
    // Input: sub/tracked.txt\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0.join("sub")), format!("Checkpoint: head={head} dirty=f95537113720031806b419746f77b7d99c167f7244a404dcbe1da2706f0e855b pending=0 fresh=yes"));
}

#[test]
fn zit_a_repository_whose_folder_name_ends_in_a_space_hashes_its_changes() {
    let repo = Repo::with_suffix(" ");
    repo.write("space.txt", "old\n");
    let head = repo.commit();
    repo.write("space.txt", "hello\n");
    // Input: space.txt\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0), format!("Checkpoint: head={head} dirty=9d46111f0f5d3d231d5be2dbc846873a5a28feb4de38960106dcfb76d205703c pending=0 fresh=yes"));
}

#[cfg(unix)]
#[test]
fn zit_a_root_reached_through_an_in_repo_symlink_hashes_the_real_paths() {
    let repo = Repo::new();
    std::fs::create_dir(repo.0.join("sub")).unwrap();
    repo.write("sub/x.rs", "old\n");
    std::os::unix::fs::symlink("sub", repo.0.join("alias")).unwrap();
    let head = repo.commit();
    repo.write("sub/x.rs", "hello\n");
    // Input: sub/x.rs\0ce013625030ba8dba906f756967f9e9ca394464a\n
    assert_eq!(footer(&repo.0.join("alias")), format!("Checkpoint: head={head} dirty=3417e47ac4a6c270347d5541dc71de3c8b7eb42a1c9a9377de95b814f63bae0d pending=0 fresh=yes"));
}

#[cfg(unix)]
#[test]
fn zit_a_root_spelled_through_a_link_to_the_top_hashes_as_the_top() {
    let repo = Repo::new();
    repo.write("top.txt", "old\n");
    let head = repo.commit();
    repo.write("top.txt", "world\n");
    let link_path = repo.0.with_extension("link");
    std::os::unix::fs::symlink(&repo.0, &link_path).unwrap();
    let link = Link(link_path);
    // Input: top.txt\0cc628ccd10742baea8241c5924df992b5c019f71\n
    assert_eq!(footer(&link.0), format!("Checkpoint: head={head} dirty=d6b6605db922c150772293f6b3e83952126cc3ae74bfbda3f052590f030faafa pending=0 fresh=yes"));
}

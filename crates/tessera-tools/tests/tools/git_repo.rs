//! A disposable git working copy, also used to drive a real served session in validation.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use ::shared::test_support::TempDir;
use ::store_location::database_path;
use ::store_handle::Store;

use super::{index_repo, IndexOptions, SearchWriter};

/// A folder with a git repository at `root`. Dropping it removes the folder (`_dir`, held only for that).
pub struct BlastRepo {
    _dir: TempDir,
    pub root: PathBuf,
}

impl BlastRepo {
    /// An empty git repository (no commit yet) at `<temp>/repo`.
    pub fn new(label: &str) -> BlastRepo {
        let repo = BlastRepo::plain(label);
        repo.git(&["init", "-q", "-b", "main"]);
        repo
    }

    /// The same folder with no `git init`, for a project that is not a repository.
    pub fn plain(label: &str) -> BlastRepo {
        let dir = TempDir::new(&format!("blast-{label}"));
        let root = dir.path.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        BlastRepo { _dir: dir, root }
    }

    /// Writes `text` at `path` under the root, creating its folders.
    pub fn write(&self, path: &str, text: &str) {
        let full = self.root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }

    /// Runs git in the root with a fixed identity and no signing; the repository-redirecting variables are removed.
    pub fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&self.root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_COMMON_DIR")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?} failed in {}", self.root.display());
    }

    /// The current commit revision.
    pub fn head(&self) -> String {
        let output = Command::new("git")
            .current_dir(&self.root)
            .args(["rev-parse", "HEAD"])
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_COMMON_DIR")
            .output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    /// Stages everything and commits it.
    pub fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }

    /// Indexes the files as they are on disk now, with one thread.
    pub fn index(&self) {
        index_at(&self.root);
    }

}

/// Indexes `root` as it is on disk, with one thread and a search sidecar.
pub fn index_at(root: &Path) {
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let result = index_repo(root, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
    assert!(result.success);
    store.close().unwrap();
}

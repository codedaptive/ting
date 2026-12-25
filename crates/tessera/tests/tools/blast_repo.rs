//! `BlastRepo`: a real git repository in a temp folder, its history built by the test, then indexed by sync's
//! `index_repo`, for `blast` and its diff and store seams end to end.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use serde_json::Value;
use ::index::{index_repo, IndexOptions};
use ::search::search::corpus::SearchWriter;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{Tool, ToolCall, ToolResult};
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use ::tool_blast::handlers::blast::{blast_definition, handle_blast, BlastTool};
use ::tool_support::project::{open_indexed_project, IndexedProject};
use ::tool_support::registry::ProjectTool;

use super::indexed_repo::fixture_slot::{fixture_slot, FixtureSlot};

pub struct BlastRepo {
    _dir: TempDir,
    pub root: PathBuf,
    _slot: FixtureSlot<'static>,
}

impl BlastRepo {
    /// An empty git repository (no commit yet) at `<temp>/repo`.
    pub fn new(label: &str) -> BlastRepo {
        let repo = BlastRepo::plain(label);
        repo.git(&["init", "-q", "-b", "main"]);
        repo
    }

    pub fn plain(label: &str) -> BlastRepo {
        let slot = fixture_slot();
        let dir = TempDir::new(&format!("blast-{label}"));
        let root = dir.path.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        BlastRepo {
            _dir: dir,
            root,
            _slot: slot,
        }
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

    /// The project opened on its own, for reading the index directly.
    pub fn project(&self) -> IndexedProject {
        IndexedProject::open(&self.root).unwrap()
    }

    /// Calls `blast` with `args` as the server does, from a session anchored at the root with `focus`.
    pub fn blast(&self, args: Value, focus: &[&str]) -> ToolResult {
        let Value::Object(args) = args else { panic!("not an object") };
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let call = ToolCall {
            project_path: self.root.clone(),
            focus: focus.iter().map(|f| f.to_string()).collect(),
            args,
            anchor: RepoAnchor { launch_dir: self.root.clone(), root: self.root.clone(), common_dir: None },
            projects: Arc::new(OpenProjects::new(opener, None)),
        };
        let result = blast_tool().call(&call).unwrap();
        assert_eq!(result.content.len(), 1);
        result
    }

    /// The text of an answer that is not an error.
    pub fn blast_text(&self, args: Value, focus: &[&str]) -> String {
        let result = self.blast(args, focus);
        assert!(!result.is_error, "{}", result.content[0].text);
        result.content[0].text.clone()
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

/// The tool as the server registers it (`blast`, with the worktree notice).
fn blast_tool() -> BlastTool {
    BlastTool {
        project: ProjectTool {
            name: "blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    }
}

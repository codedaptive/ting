//! Explore names the seeded index's state until its real catch-up completes.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde_json::json;
use ::cli_registry::tool_registry;
use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::ccvcslib::{GitVcs, Vcs};
use ::search_writer::SearchWriter;
use ::server_core::allowlist::ToolAllowlist;
use ::tool_protocol::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::tool_protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::store::{location::database_path, location::DEFAULT_INDEX_DIR, Store};
use ::tool_support::project::open_indexed_project;

use crate::blast_repo::BlastRepo;

#[derive(Default)]
struct RecordingSync(Mutex<Vec<PathBuf>>);

impl FreshSync for RecordingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        let store = Store::open_writer(&database_path(root)).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
        let result = sync_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        store.close().map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        Ok(result.added.len() + result.modified.len() + result.removed.len())
    }
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args).current_dir(root)
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR")
        .output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn zit_explore_copied_in_revision_until_catch_up() {
    let repo = BlastRepo::new("explore-copied-in");
    let paths = ["src/x.rs", "src/y.rs", "src/z.rs", "src/w.rs"];
    for path in paths {
        repo.write(path, "pub fn fixture() {}\n");
    }
    repo.write(".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    repo.commit("first");
    let first = git(&repo.root, &["rev-parse", "HEAD"]);
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    let db = database_path(&repo.root);
    let store = Store::open_writer(&db).unwrap();
    let mut search = SearchWriter::open(&db).unwrap();
    assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    drop(search);

    let target = repo.root.parent().unwrap().join("target");
    repo.git(&["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
    for path in paths {
        let modified = std::fs::metadata(repo.root.join(path)).unwrap().modified().unwrap();
        std::fs::File::options().write(true).open(target.join(path)).unwrap().set_modified(modified).unwrap();
    }
    for (from, to) in vcs.ignore_rule_files(&repo.root).unwrap().iter().zip(vcs.ignore_rule_files(&target).unwrap()) {
        if from != &to {
            if let Ok(bytes) = std::fs::read(from) {
                std::fs::create_dir_all(to.parent().unwrap()).unwrap();
                std::fs::write(to, bytes).unwrap();
            }
        }
    }
    repo.seed_closed_index(&target);
    let store = Store::open_writer(&database_path(&target)).unwrap();
    assert!(store.copied_in().unwrap());
    let before = store.write_count().unwrap();
    store.close().unwrap();

    std::fs::write(target.join("src/new.rs"), "pub fn unrelated() {}\n").unwrap();
    git(&target, &["add", "src/new.rs"]);
    git(&target, &["commit", "-q", "-m", "second"]);
    let second = git(&target, &["rev-parse", "HEAD"]);
    let call = ToolCall {
        project_path: target.clone(), focus: vec![],
        args: json!({"query": "src/x.rs"}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: target.clone(), root: target.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None)),
    };
    let sync = RecordingSync::default();
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let tool = registry.get("explore").unwrap();
    let result = tool.call_in_session(&call, &session).unwrap();
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(sync.0.lock().unwrap().is_empty(), "unexpected catch-up: {text}");
    assert!(!text.lines().any(|line| line.starts_with("Folder:")), "{text}");
    assert!(text.ends_with(&format!("\n\nIndex: {first} write {before}")), "{text}");

    let store = Store::open_writer(&database_path(&target)).unwrap();
    let result = ::index_overlay::sync_base(&target, &store, &mut None, &vcs, &options, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(!store.copied_in().unwrap());
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(second.as_str()));
    let after = store.write_count().unwrap();
    store.close().unwrap();
    tool_protocol::contracts::fresh_sync::immediate(&RecordingSync::default(), &target, Ok(0));
    git(&target, &["checkout", "-q", "--detach", &first]);
    let result = tool.call(&call).unwrap();
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.ends_with(&format!("\n\nFolder: {first}\nIndex: {second} write {after}")), "{text}");
}

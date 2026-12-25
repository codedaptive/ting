// codechi:test rit
//! Explore catches up a moved, missing or empty revision before reading source; an answer that cannot wait ends
//! with a `Stale:` line for each used file that differs, then `Folder:` (only when the revision moved: a file deleted
//! from an unmoved folder gets none) and `Index:` (SPEC-codegraph-server rule 55).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::json;
use ::cli::registry::tool_registry;
use ::index::{index_repo, sync_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::search::search::corpus::SearchWriter;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
use ::store::{location::{database_path, search_index_file_path}, schema::INDEXED_AT_COMMIT_KEY, LayeredStore, MetadataWrites, Store, StoreBatch};
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::open_indexed_project_over::open_indexed_project_over;

use crate::blast_repo::BlastRepo;

#[derive(Default)]
struct RevisionSync {
    calls: Mutex<Vec<PathBuf>>,
    fail: bool,
}

impl FreshSync for RevisionSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.calls.lock().unwrap().push(root.to_path_buf());
        if self.fail {
            return Err(FreshSyncError::Failed("sync failed".into()));
        }
        let store = Store::open_writer(&database_path(root)).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
        let result = sync_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        store.close().map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        Ok(result.added.len() + result.modified.len() + result.removed.len())
    }
}

fn run_case(case: &str) {
    let repo = BlastRepo::new(case);
    repo.write("src/x.rs", "pub fn x() {}\n");
    repo.write("src/y.rs", "pub fn y() {}\n");
    repo.commit("first");
    let first = repo.head();
    repo.write("src/x.rs", "pub fn x() {}\npub fn only_second() {}\n");
    if matches!(case, "checkout-deleted" | "worktree-deleted") {
        repo.write("src/deleted.rs", "pub fn deleted() {}\n");
    }
    repo.commit("second");
    let second = repo.head();
    let db = database_path(&repo.root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    let mut search = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    if case == "empty-revision" {
        store.set_metadata(INDEXED_AT_COMMIT_KEY, "", 1000).unwrap();
    }
    store.close().unwrap();
    if case == "no-revision" {
        repo.git(&["checkout", "--orphan", "unborn"]);
    } else if case == "worktree-deleted" {
        std::fs::remove_file(repo.root.join("src/deleted.rs")).unwrap();
    } else if case != "empty-revision" {
        repo.git(&["checkout", "--detach", &first]);
    }
    let overlay = if case == "layered" {
        let overlay = BlastRepo::new("revision-layered-overlay");
        overlay.write("src/x.rs", "pub fn x() {}\n");
        overlay.write("src/y.rs", "pub fn y() {}\n");
        overlay.commit("overlay first");
        let overlay_first = overlay.head();
        overlay.write("src/x.rs", "pub fn x() {}\npub fn only_second() {}\n");
        overlay.commit("overlay second");
        let overlay_second = overlay.head();
        let overlay_db = database_path(&overlay.root);
        std::fs::create_dir_all(overlay_db.parent().unwrap()).unwrap();
        let layer = LayeredStore::create(&overlay_db, Box::new(Store::open_reader(&db).unwrap())).unwrap();
        layer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
        layer.set_metadata(INDEXED_AT_COMMIT_KEY, &overlay_second, 1000).unwrap();
        drop(layer);
        overlay.git(&["checkout", "--detach", &overlay_first]);
        Some((overlay, overlay_first, overlay_second))
    } else {
        None
    };
    let root = overlay.as_ref().map_or(&repo.root, |(overlay, _, _)| &overlay.root);
    let opener: ProjectOpener = if overlay.is_some() {
        let base = repo.root.clone();
        Arc::new(move |root| open_indexed_project_over(root, &[base.clone()]))
    } else {
        Arc::new(open_indexed_project)
    };
    let query = match case {
        "checkout-deleted" | "worktree-deleted" => "src/deleted.rs",
        "cannot-wait" | "failing-sync" | "no-revision" | "layered" => "src/x.rs",
        _ => "src/y.rs",
    };
    let call = ToolCall {
        project_path: root.clone(), focus: vec![],
        args: json!({"query": query}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let sync = RevisionSync { fail: matches!(case, "failing-sync" | "no-revision"), ..RevisionSync::default() };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let tool = registry.get("explore").unwrap();
    let result = if matches!(case, "cannot-wait" | "checkout-deleted" | "worktree-deleted" | "layered") {
        tool.call(&call)
    } else {
        tool.call_in_session(&call, &session)
    }.unwrap();
    assert!(!result.is_error, "{case}: {:?}", result.content);
    let text = &result.content[0].text;
    let calls = sync.calls.lock().unwrap();
    match case {
        "cannot-wait" | "failing-sync" | "checkout-deleted" => {
            if case == "failing-sync" {
                assert_eq!(*calls, [root.clone()], "{case}: {text}");
            } else {
                assert!(calls.is_empty(), "{case}: {text}");
            }
            let stale = if case == "checkout-deleted" { "src/deleted.rs" } else { "src/x.rs" };
            assert!(text.ends_with(&format!("\n\nStale: {stale}\nFolder: {first}\nIndex: {second} write 1")), "{case}: {text}");
        }
        "worktree-deleted" => {
            assert!(calls.is_empty(), "{case}: {text}");
            assert!(text.ends_with(&format!("\n\nStale: src/deleted.rs\nIndex: {second} write 1")), "{case}: {text}");
        }
        "no-revision" => {
            assert_eq!(*calls, [root.clone()], "{case}: {text}");
            assert!(text.ends_with(&format!("\n\nFolder: no revision\nIndex: {second} write 1")), "{case}: {text}");
        }
        "layered" => {
            assert!(calls.is_empty(), "{case}: {text}");
            let (_, overlay_first, overlay_second) = overlay.as_ref().unwrap();
            assert_eq!(text.lines().filter(|line| line.starts_with("Folder:")).count(), 1, "{text}");
            assert!(text.ends_with(&format!("\n\nStale: src/x.rs\nFolder: {overlay_first}\nIndex: {overlay_second} write 1\nIndex: {second} write 1")), "{case}: {text}");
        }
        _ => {
            assert_eq!(*calls, [root.clone()], "{case}: {text}");
            let (revision, writes) = if case == "empty-revision" { (&second, 1) } else { (&first, 2) };
            assert!(text.ends_with(&format!("\n\nIndex: {revision} write {writes}")), "{case}: {text}");
        }
    }
}

mod zit_explore_revision_catch_up {
    use super::run_case;

    macro_rules! rows {
        ($($name:ident: $case:literal),+ $(,)?) => {
            $(#[test] fn $name() { run_case($case); })+
        };
    }
    rows!(
        moved_unchanged_file: "moved-unchanged-file",
        empty_revision: "empty-revision",
        cannot_wait: "cannot-wait",
        checkout_deleted: "checkout-deleted",
        worktree_deleted: "worktree-deleted",
        failing_sync: "failing-sync",
        no_revision: "no-revision",
        layered: "layered",
    );
}

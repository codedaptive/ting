// codechi:test rit
//! Explore answers immediately after a checkout, including unfinished syncs (spec rules 53, 55 and 56).
//!
//! Each row indexes a commit, checks out an older one and calls `explore` on `src/x.rs` (unless it names
//! another query):
//! - `caught_up`: the fresh sync finishes in time, so the answer has no `Stale:` or `Folder:` line.
//! - `cannot_wait`: the sync does nothing, so the answer lists `src/x.rs` as stale and names both revisions.
//! - `cold_no_revision`: the cold build recorded no revision; the changed file is stale without a folder line.
//! - `mid_sync_recorded` and `mid_sync_no_revision`: a finished sync is marked incomplete by hand; the former
//!   also restores the PIN revision. The answer reports "May be missing edges: the index's last build or sync did not finish".
//! - `explore_miss` and `explore_not_in_index`: a query that matches nothing, and an untracked file queried by path;
//!   each answer still names the folder's revision before the `Index:` line.
//! - `explore_stale_layer_guidance`: an index layer not caught up over its base's new revision answers its guidance,
//!   ending with the `Folder:` and `Index:` lines.
//! - `unindexed_on_disk`: an untracked file absent from the index is never shown as indexed source.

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
use ::store::{location::database_path, schema::{INDEXED_AT_COMMIT_KEY, INDEX_INCOMPLETE_KEY}, Store};
use ::tool_support::project::open_indexed_project;

use crate::blast_repo::BlastRepo;

struct CheckoutSync {
    calls: Mutex<Vec<PathBuf>>,
    catch_up: bool,
}

impl FreshSync for CheckoutSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.calls.lock().unwrap().push(root.to_path_buf());
        if !self.catch_up {
            return Ok(0);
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
    repo.write("src/y.rs", "pub fn y() { x(); }\n");
    repo.commit("pin-old");
    let old = repo.head();
    repo.write("src/x.rs", "pub fn x() {}\npub fn only_pin() {}\n");
    repo.commit("pin");
    let pin = repo.head();
    let db = database_path(&repo.root);
    let vcs = GitVcs::default();
    let options = IndexOptions {
        git: if matches!(case, "mid_sync_no_revision" | "cold_no_revision") { None } else { Some(&vcs) },
        threads: 1,
        ..IndexOptions::default()
    };
    let store = Store::open_writer(&db).unwrap();
    let mut search = SearchWriter::open(&db).unwrap();
    assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    drop(search);
    repo.git(&["checkout", "--detach", &old]);

    if matches!(case, "mid_sync_recorded" | "mid_sync_no_revision") {
        let store = Store::open_writer(&db).unwrap();
        sync_repo(&repo.root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        if case == "mid_sync_recorded" {
            store.set_metadata(INDEXED_AT_COMMIT_KEY, &pin, 1000).unwrap();
        }
        store.set_metadata(INDEX_INCOMPLETE_KEY, "1", 1000).unwrap();
        store.close().unwrap();
    }

    if case == "explore_not_in_index" {
        repo.write("src/untracked.rs", "pub fn untracked() {}\n");
    }
    let query = match case {
        "explore_miss" => "no_such_thing_anywhere",
        "explore_not_in_index" => "src/untracked.rs",
        _ => "src/x.rs",
    };
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: repo.root.clone(),
        focus: vec![],
        args: json!({"query": query}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let sync = CheckoutSync { calls: Mutex::new(Vec::new()), catch_up: case == "caught_up" };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let result = registry.get("explore").unwrap().call_in_session(&call, &session).unwrap();
    let text = &result.content[0].text;
    assert!(!result.is_error, "{case}: {text}");
    let calls = sync.calls.lock().unwrap();
    if case == "mid_sync_no_revision" {
        assert!(calls.is_empty(), "{case}: {calls:?}\n{text}");
    } else {
        assert_eq!(*calls, [repo.root.clone()], "{case}: {text}");
    }
    assert!(!text.lines().any(|line| line.contains("only_pin")), "{case}: {text}");
    if matches!(case, "cannot_wait" | "cold_no_revision") {
        assert!(text.contains("source omitted"), "{case}: {text}");
        assert!(!text.lines().any(|line| line.ends_with("pub fn x() {}")), "{case}: {text}");
    }
    // Rules 53 and 55: the completeness line (rule 56's incomplete index) comes first, then `Stale:`, `Folder:` and `Index:`.
    let unfinished = "\nMay be missing edges: the index's last build or sync did not finish\n";
    let tail = match case {
        "caught_up" => format!("\n\nIndex: {old} write 2"),
        "cannot_wait" => format!("\n\nStale: src/x.rs\nFolder: {old}\nIndex: {pin} write 1"),
        "cold_no_revision" => "\n\nStale: src/x.rs\nIndex: no revision write 1".to_owned(),
        "mid_sync_recorded" => format!("{unfinished}Stale: src/x.rs\nFolder: {old}\nIndex: {pin} write 2"),
        "mid_sync_no_revision" => format!("{unfinished}Index: no revision write 2"),
        "explore_miss" | "explore_not_in_index" => format!("\n\nFolder: {old}\nIndex: {pin} write 1"),
        _ => unreachable!(),
    };
    if matches!(case, "caught_up" | "mid_sync_no_revision" | "cold_no_revision") {
        assert!(!text.lines().any(|line| line.starts_with("Folder:")), "{case}: {text}");
    }
    assert!(text.ends_with(&tail), "{case}: expected tail {tail:?}\nactual text:\n{text}");
}

mod zit_explore_branch_switch {
    use super::*;

    #[test]
    fn unindexed_on_disk() {
        let repo = BlastRepo::new("unindexed-on-disk");
        repo.write("src/x.rs", "pub fn x() {}\n");
        repo.commit("indexed");
        repo.index();
        repo.write("src/z.rs", "pub fn z_only_disk() {}\n");
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let call = ToolCall {
            project_path: repo.root.clone(), focus: vec![],
            args: json!({"query": "src/z.rs"}).as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
            projects: Arc::new(OpenProjects::new(opener, None)),
        };
        let sync = CheckoutSync { calls: Mutex::new(Vec::new()), catch_up: false };
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
        let registry = tool_registry();
        let result = registry.get("explore").unwrap().call_in_session(&call, &session).unwrap();
        assert!(!result.is_error, "{:?}", result.content);
        let text = &result.content[0].text;
        assert!(!text.lines().any(|line| line.contains("z_only_disk")), "{text}");
    }

    macro_rules! rows {
        ($($name:ident: $case:literal),+ $(,)?) => {
            $(#[test] fn $name() { run_case($case); })+
        };
    }
    rows!(
        caught_up: "caught_up",
        cannot_wait: "cannot_wait",
        cold_no_revision: "cold_no_revision",
        mid_sync_recorded: "mid_sync_recorded",
        mid_sync_no_revision: "mid_sync_no_revision",
        explore_miss: "explore_miss",
        explore_not_in_index: "explore_not_in_index",
    );

    #[test]
    fn explore_stale_layer_guidance() {
        crate::tool_source_branch_switch::run_guidance("explore");
    }
}

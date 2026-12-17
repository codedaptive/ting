//! `fresh: true` through a served tool in a session: the registered `files` tool, a real index
//! (`IndexedRepo`) and a `FreshSync` lent through `SessionCall::with_fresh_sync` that really syncs the root with
//! `sync_repo`. The wait runs before the answer, so the answer lists the file the sync added and ends
//! `pending=0 fresh=yes`, though the call asks for no `checkpoint`; `fresh: false` neither syncs nor adds a footer.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};
use ::cli_registry::tool_registry;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::root_api::RepoAnchor;
use ::tool_protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
use ::store_location::database_path;
use ::store_handle::Store;

use crate::indexed_repo::IndexedRepo;

/// A `FreshSync` that syncs the root's index on disk and records each root it was asked to sync.
#[derive(Default)]
pub(crate) struct SyncingFreshSync(pub(crate) Mutex<Vec<PathBuf>>);

impl FreshSync for SyncingFreshSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        let store = Store::open_writer(&database_path(root)).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let synced = sync_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        store.close().map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        Ok(synced.added.len() + synced.modified.len() + synced.removed.len())
    }
}

/// `src/a.rs` indexed, then `src/b.rs` written and not yet synced.
fn repo_with_a_pending_file(label: &str) -> IndexedRepo {
    let repo = IndexedRepo::new(label, &[("src/a.rs", "pub fn a() {}\n")]);
    std::fs::write(repo.root().join("src/b.rs"), "pub fn b() {}\n").unwrap();
    repo
}

/// The text of `files` (flat) with `fresh` added to its arguments, called in a session lending `sync`.
fn files_in_session(repo: &IndexedRepo, fresh: Value, sync: &SyncingFreshSync) -> String {
    let Value::Object(args) = json!({"format": "flat", "fresh": fresh}) else { unreachable!() };
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor { launch_dir: repo.root().to_path_buf(), root: repo.root().to_path_buf(), common_dir: None },
        projects: repo.projects.clone(),
    };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(sync);
    let result = tool_registry().get("files").unwrap().call_in_session(&call, &session).unwrap();
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

fn rit_tools_fresh_in_a_session_syncs_the_root_once_before_answering_and_ends_fresh() {
    let repo = repo_with_a_pending_file("fresh-session");
    let sync = SyncingFreshSync::default();
    let text = files_in_session(&repo, json!(true), &sync);
    assert_eq!(*sync.0.lock().unwrap(), [repo.root().to_path_buf()]);
    tool_protocol::contracts::fresh_sync::immediate(&SyncingFreshSync::default(), repo.root(), Ok(0));
    assert!(text.starts_with("**Files (2)**\n"), "the answer is read after the sync: {text}");
    assert!(text.contains("- src/b.rs ("), "{text}");
    assert!(text.ends_with("\n\nCheckpoint: head=none dirty=none pending=0 fresh=yes"), "{text}");
}

fn rit_tools_fresh_false_in_a_session_neither_syncs_nor_adds_a_footer() {
    let repo = repo_with_a_pending_file("fresh-false");
    let sync = SyncingFreshSync::default();
    let text = files_in_session(&repo, json!(false), &sync);
    assert!(sync.0.lock().unwrap().is_empty());
    assert!(text.starts_with("**Files (1)**\n"), "{text}");
    assert!(!text.contains("Checkpoint:"), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_tools_fresh_in_a_session_syncs_the_root_once_before_answering_and_ends_fresh,
        rit_tools_fresh_false_in_a_session_neither_syncs_nor_adds_a_footer,
    );
}

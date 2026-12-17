//! Source-bearing tool answers, taken from the served registry, catch up stale files before returning one index state.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};
use ::cli_registry::tool_registry;
use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::root_api::RepoAnchor;
use ::tool_protocol::{FreshSync, FreshSyncError, SessionCall, Tool, ToolCall};

use crate::indexed_repo::IndexedRepo;
use crate::tool_fresh::SyncingFreshSync;

const OLD: &str = "pub fn target() { let old_marker = 7; }\n";
const NEW: &str = "pub fn target() { let new_marker_after_sync = 8; }\n";

#[derive(Default)]
struct FailingSync(Mutex<Vec<PathBuf>>);

impl FreshSync for FailingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        Err(FreshSyncError::Failed("sync failed".into()))
    }
}

fn answer(repo: &IndexedRepo, kind: &str, sync: &dyn FreshSync, bare: bool) -> String {
    let args = match kind {
        "explore" => json!({"query": "target"}),
        "symbol" => json!({"symbol": "target", "includeCode": true}),
        "file" => json!({"file": "src/a.rs"}),
        _ => panic!("unknown tool case {kind}"),
    };
    let Value::Object(args) = args else { unreachable!() };
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor { launch_dir: repo.root().to_path_buf(), root: repo.root().to_path_buf(), common_dir: None },
        projects: repo.projects.clone(),
    };
    // Both tools come from the served registry, so the node rows prove that `node` as registered
    // catches a stale file up in a session (server spec rule 55).
    let registry = tool_registry();
    let name = if kind == "explore" { "explore" } else { "node" };
    let tool: &dyn Tool = registry.get(name).unwrap();
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(sync);
    let result = if bare { tool.call(&call) } else { tool.call_in_session(&call, &session) }.unwrap();
    assert!(!result.is_error, "{kind}: {:?}", result.content);
    assert_eq!(result.content.len(), 1);
    result.content[0].text.clone()
}

fn catch_up(kind: &str) {
    let repo = IndexedRepo::new("catch-up", &[("src/a.rs", OLD)]);
    std::fs::write(repo.root().join("src/a.rs"), NEW).unwrap();
    let sync = SyncingFreshSync::default();
    let text = answer(&repo, kind, &sync, false);
    assert_eq!(*sync.0.lock().unwrap(), [repo.root().to_path_buf()], "{kind}: {text}");
    assert!(text.contains("new_marker_after_sync"), "{kind}: {text}");
    assert!(!text.contains("old_marker"), "{kind}: {text}");
    assert!(!text.contains("\nStale:"), "{kind}: {text}");
    assert!(text.ends_with("\n\nIndex: no revision write 2"), "{kind}: {text}");
}

fn stale_catch_up(kind: &str, bare: bool) {
    let repo = IndexedRepo::new("stale-catch-up", &[("src/a.rs", OLD)]);
    std::fs::write(repo.root().join("src/a.rs"), NEW).unwrap();
    tool_protocol::contracts::fresh_sync::immediate(
        &FailingSync::default(), Path::new("/repo"), Err(FreshSyncError::Failed("sync failed".into())),
    );
    let sync = FailingSync::default();
    let text = answer(&repo, kind, &sync, bare);
    let expected = if bare { Vec::new() } else { vec![repo.root().to_path_buf()] };
    assert_eq!(*sync.0.lock().unwrap(), expected, "{kind}: {text}");
    assert!(!text.contains("old_marker"), "{kind}: {text}");
    assert!(!text.contains("new_marker_after_sync"), "{kind}: {text}");
    assert!(text.ends_with("\n\nStale: src/a.rs\nIndex: no revision write 1"), "{kind}: {text}");
}

fn unchanged_catch_up(kind: &str) {
    let repo = IndexedRepo::new("unchanged-catch-up", &[("src/a.rs", OLD)]);
    let sync = SyncingFreshSync::default();
    let text = answer(&repo, kind, &sync, false);
    assert!(sync.0.lock().unwrap().is_empty(), "{kind}: {text}");
    assert!(text.contains("old_marker"), "{kind}: {text}");
    assert!(!text.contains("\nStale:"), "{kind}: {text}");
    assert!(text.ends_with("\n\nIndex: no revision write 1"), "{kind}: {text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, catch_up;
        explore_catch_up: ("explore"),
        node_symbol_catch_up: ("symbol"),
        node_file_catch_up: ("file"),
    );
    rows!(cases, stale_catch_up;
        explore_stale_catch_up_failed: ("explore", false),
        node_symbol_stale_catch_up_failed: ("symbol", false),
        node_file_stale_catch_up_failed: ("file", false),
        explore_stale_catch_up_bare: ("explore", true),
        node_symbol_stale_catch_up_bare: ("symbol", true),
        node_file_stale_catch_up_bare: ("file", true),
    );
    rows!(cases, unchanged_catch_up;
        explore_unchanged_catch_up: ("explore"),
        node_symbol_unchanged_catch_up: ("symbol"),
        node_file_unchanged_catch_up: ("file"),
    );
}

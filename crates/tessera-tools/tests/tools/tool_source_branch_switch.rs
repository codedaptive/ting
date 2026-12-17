//! Symbol and node answers after a checkout (server spec rules 53 and 55): the answers that show source, a miss, a
//! file the index does not hold and a layer's catch-up guidance name the folder's revision; a node answer without
//! source (`symbolsOnly`, no `includeCode`) names none, and no catch-up is made for the revision.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::cli_registry::tool_registry;
use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::ccvcslib::GitVcs;
use ::search_writer::SearchWriter;
use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::root_api::RepoAnchor;
use ::server_core_projects::projects::{OpenProjects, ProjectOpener};
use ::tool_protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
use ::store_location::database_path;
use ::store_handle::Store;
use ::tool_support_project::open_indexed_project;
use serde_json::{json, Value};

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

mod checkout;
use checkout::*;

pub(super) fn run_guidance(tool: &str) {
    use ::shared_model::NodeKind;
    use graph_data::{status::INDEXED_AT_COMMIT_KEY, StoreBatch};
    use ::store_overlay::LayeredStore;
    use ::tool_support_project::open_indexed_project_over::open_indexed_project_over;
    use ::tool_support_project::test_project::TestProject;
    use crate::project::{file, node};

    let nodes = [node("target", NodeKind::Function, "Target", "base.rs", 1)];
    let base = TestProject::with_rows("moved-guidance-base", &nodes, &[], &[file("base.rs")], false);
    let overlay = BlastRepo::new("moved-guidance-overlay");
    overlay.write("src/x.rs", "pub fn x() {}\n");
    overlay.commit("old");
    let old = overlay.head();
    overlay.write("src/x.rs", "pub fn x() {}\npub fn later() {}\n");
    overlay.commit("pin");
    let pin = overlay.head();
    let layer = LayeredStore::create(
        &database_path(&overlay.root),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    ).unwrap();
    layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, &pin)], 0).unwrap();
    drop(layer);
    let writer = Store::open_writer(&database_path(base.root())).unwrap();
    let later = [node("later", NodeKind::Function, "Later", "later.rs", 1)];
    writer.finish_index_job(&StoreBatch { nodes: &later, files: &[file("later.rs")], ..StoreBatch::default() }, &[], 0).unwrap();
    writer.close().unwrap();
    overlay.git(&["checkout", "--detach", &old]);

    let base_root = base.root().to_path_buf();
    let opener: ProjectOpener = Arc::new(move |root| open_indexed_project_over(root, &[base_root.clone()]));
    let args = match tool {
        "node" => json!({"symbol": "Target", "includeCode": true}),
        "symbol" => json!({"symbol": "Target"}),
        "explore" => json!({"query": "Target"}),
        _ => unreachable!(),
    };
    let call = ToolCall {
        project_path: overlay.root.clone(), focus: vec![], args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: overlay.root.clone(), root: overlay.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    tool_protocol::contracts::fresh_sync::immediate(
        &CheckoutSync { calls: Mutex::default(), catch_up: false }, Path::new("/repo"), Ok(0),
    );
    let sync = CheckoutSync { calls: Mutex::new(Vec::new()), catch_up: false };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let result = registry.get(tool).unwrap().call_in_session(&call, &session).unwrap();
    let text = &result.content[0].text;
    assert!(!result.is_error, "{tool}: {text}");
    assert_eq!(*sync.calls.lock().unwrap(), [overlay.root.clone()], "{tool}: {text}");
    let folder = overlay.root.canonicalize().unwrap().display().to_string();
    let guidance = format!("The index layer for {folder} is being brought up to date over its base's new revision, so it has no answer yet: call again shortly.");
    if tool == "symbol" {
        let answer: Value = serde_json::from_str(text).unwrap();
        assert_eq!(answer["message"], guidance, "{text}");
        assert_eq!(answer.get("folderRevision"), Some(&json!(old)), "{text}");
        let index_pos = text.find("\"indexState\"").unwrap();
        let folder_pos = text.find("\"folderRevision\"").unwrap();
        assert!(!text[index_pos..folder_pos].contains("\n  \""), "{text}");
    } else {
        assert!(text.starts_with(&guidance), "{text}");
        let tail = format!("\n\nFolder: {old}\nIndex: {pin} write 1\nIndex: no revision write 2");
        assert!(text.ends_with(&tail), "{tool}: expected tail {tail:?}\nactual text:\n{text}");
    }
}

mod zit_source_branch_switch {
    use super::run_case;
    fn node_stale_layer_guidance() { super::run_guidance("node"); }
    fn symbol_stale_layer_guidance() { super::run_guidance("symbol"); }

    pub(crate) fn cases(cases: &mut crate::Cases) {
        rows!(cases, run_case;
            symbol_unchanged_file_caught_up: ("symbol_unchanged_file_caught_up"),
            symbol_unchanged_file_cannot_wait: ("symbol_unchanged_file_cannot_wait"),
            symbol_changed_file_cannot_wait: ("symbol_changed_file_cannot_wait"),
            node_unchanged_file_caught_up: ("node_unchanged_file_caught_up"),
            node_unchanged_file_cannot_wait: ("node_unchanged_file_cannot_wait"),
            node_changed_file_cannot_wait: ("node_changed_file_cannot_wait"),
            symbol_no_revision_folder: ("symbol_no_revision_folder"),
            node_not_found_include_code: ("node_not_found_include_code"),
            node_file_not_in_index: ("node_file_not_in_index"),
            node_symbols_only_none: ("node_symbols_only_none"),
            node_without_include_code_none: ("node_without_include_code_none"),
            symbol_miss: ("symbol_miss"),
        );
        scenarios!(cases;
            node_stale_layer_guidance,
            symbol_stale_layer_guidance,
        );
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    zit_source_branch_switch::cases(cases);
}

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
use graph_data::status::{INDEXED_AT_COMMIT_KEY, INDEX_INCOMPLETE_KEY};
use ::store_location::database_path;
use ::store_handle::Store;
use ::tool_support_project::open_indexed_project;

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

mod zit_explore_branch_switch {
    use super::*;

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
        tool_protocol::contracts::fresh_sync::immediate(
            &CheckoutSync { calls: Mutex::default(), catch_up: false }, Path::new("/repo"), Ok(0),
        );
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

    fn explore_stale_layer_guidance() {
        crate::tool_source_branch_switch::run_guidance("explore");
    }

    pub(crate) fn cases(cases: &mut crate::Cases) {
        rows!(cases, run_case;
            caught_up: ("caught_up"),
            cannot_wait: ("cannot_wait"),
            cold_no_revision: ("cold_no_revision"),
            mid_sync_recorded: ("mid_sync_recorded"),
            mid_sync_no_revision: ("mid_sync_no_revision"),
            explore_miss: ("explore_miss"),
            explore_not_in_index: ("explore_not_in_index"),
        );
        scenarios!(cases;
            unindexed_on_disk,
            explore_stale_layer_guidance,
        );
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    zit_explore_branch_switch::cases(cases);
}

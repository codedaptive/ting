//! Explore catches up a moved, missing or empty revision before reading source; an answer that cannot wait ends
//! with a `Stale:` line for each used file that differs, then `Folder:` (only when the revision moved: a file deleted
//! from an unmoved folder gets none) and `Index:` (SPEC-codegraph-server rule 55).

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
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::store_location::database_path;
use ::store_overlay::LayeredStore;
use ::graph_api::MetadataWrites;
use ::store_handle::Store;
use ::graph_data::StoreBatch;
use ::tool_support_project::open_indexed_project;
use ::tool_support_project::open_indexed_project_over::open_indexed_project_over;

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

mod revision;
use revision::*;

mod zit_explore_revision_catch_up {
    use super::run_case;

    pub(crate) fn cases(cases: &mut crate::Cases) {
        rows!(cases, run_case;
            moved_unchanged_file: ("moved-unchanged-file"),
            empty_revision: ("empty-revision"),
            cannot_wait: ("cannot-wait"),
            checkout_deleted: ("checkout-deleted"),
            worktree_deleted: ("worktree-deleted"),
            failing_sync: ("failing-sync"),
            no_revision: ("no-revision"),
            layered: ("layered"),
        );
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    zit_explore_revision_catch_up::cases(cases);
}

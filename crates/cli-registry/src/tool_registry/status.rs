//! Read status against the open project, its data folder and the live rebuild lock.

use cli_index_report::StatusFacts;
use graph_data::{StateRead, WorktreeIndexMismatch};
use std::path::Path;
use tool_protocol::ProjectHandle;
use cli_index_report::read_status_facts;
use cli_index_report::with_index_facts;
use ::extract_base_records::EXTRACTION_VERSION;
use ::host_lock_rebuild::{is_rebuild_in_progress_at_path, REBUILD_LOCK_FILE};
use ::host_lock_index::read_index_identity_at_database;
use ::index_status::read_index_status_facts;
use repo_state_freshness::count_changes_since_index;
use ::store_location::{database_path_in, index_dir_in};
use store_kit::StoreError;
use store_wal::WAL_HEAL_THRESHOLD_BYTES;
use ::watcher_scope::project_index::project_scan_config_in;

/// The status of the index open at `project_path` from the data folder `folder` (None resolved per root, as
/// `index_dir_in` gives it), read within one state of the index (`read_state`, server spec rule 54): the
/// folder's path, its sizes, the changes since the index (the fork's unbounded `getChangedFiles`, walking the root
/// past that folder), the sidecar, whether a rebuild of the root is in progress in that same folder (its
/// `REBUILD_LOCK_FILE`, judged against its own database's identity: `is_rebuild_in_progress_at_path`) and the
/// extraction version, then the graph statistics (`read_status_facts`) and the index's status facts
/// (`read_index_status_facts`: build stamps, state, re-index advice, framework changes, health). A store error is its
/// Display text.
pub(super) fn read_facts(
    project: &dyn ProjectHandle,
    project_path: &Path,
    folder: Option<&str>,
    mismatch: Option<WorktreeIndexMismatch>,
) -> Result<StateRead<StatusFacts>, String> {
    let index_path = index_dir_in(project_path, folder);
    let scan = project_scan_config_in(project.root(), &index_path.file_name().unwrap_or_default().to_string_lossy());
    let read = |project: &dyn ProjectHandle| -> Result<StatusFacts, StoreError> {
        let store = project.graph();
        let facts = StatusFacts {
            index_path: index_path.clone(),
            db_bytes: project.graph().db_size_bytes(),
            wal_bytes: project.graph().wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            changes: count_changes_since_index(project.sources(), project.root(), store, &scan)?,
            search_sidecar: project.search().has_sidecar(),
            rebuild_in_progress: is_rebuild_in_progress_at_path(
                project_path,
                &index_path.join(REBUILD_LOCK_FILE),
                folder,
                || read_index_identity_at_database(&database_path_in(project_path, folder)),
            ),
            mismatch: mismatch.clone(),
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.to_path_buf(),
            ..Default::default()
        };
        let facts = read_status_facts(store, facts)?;
        Ok(with_index_facts(facts, read_index_status_facts(store, project.root())?))
    };
    project.read_state(|p| read(p).map_err(Into::into)).map_err(|e| e.to_string())
}

use super::open_failure::OpenFailure;
use super::with_build_facts::with_build_facts;
use super::with_sidecar_presence::with_sidecar_presence;
use ::extract_base::EXTRACTION_VERSION;
use ::host_lock::writer::{is_rebuild_in_progress_at_path, read_index_identity_at_database, REBUILD_LOCK_FILE};
use ::index::read_index_build_facts;
use std::path::Path;
use super::status_facts::StatusFacts;
use ::store::location::{database_path_in, index_dir_in};
use ::store::{StateRead, StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::tool_support::project::{stat_index, IndexedProject};

pub(super) fn read_facts(
    project: &IndexedProject,
    project_path: &Path,
    folder: Option<&str>,
) -> Result<StateRead<StatusFacts>, OpenFailure> {
    let index_path = index_dir_in(project_path, folder);
    let read = |project: &IndexedProject| -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let facts = StatusFacts {
            index_path: index_path.clone(),
            db_bytes: stat_index(project.db_path()).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            rebuild_in_progress: is_rebuild_in_progress_at_path(
                project_path,
                &index_path.join(REBUILD_LOCK_FILE),
                folder,
                || read_index_identity_at_database(&database_path_in(project_path, folder)),
            ),
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.to_path_buf(),
            ..Default::default()
        };
        let facts = with_sidecar_presence(facts, project);
        Ok(with_build_facts(facts, read_index_build_facts(store)?, store.last_indexed_at()?))
    };
    project.graph().store().read_one_state(|_| read(project)).map_err(|error| {
        if let StoreError::StaleLayer { .. } = error {
            if let Some((behind, states)) = project.stale_layer_states() {
                return OpenFailure::StaleLayer(::tool_support::handlers::stale_layer_answer(&behind, states, false));
            }
        }
        OpenFailure::Error(error.to_string())
    })
}

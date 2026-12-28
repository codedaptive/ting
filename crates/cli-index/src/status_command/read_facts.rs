use super::open_failure::OpenFailure;
use super::with_build_facts::with_build_facts;
use super::with_sidecar_presence::with_sidecar_presence;
use ::extract_base::EXTRACTION_VERSION;
use ::host_lock::writer::{is_rebuild_in_progress_at_path, read_index_identity_at_database};
use ::store::location::REBUILD_LOCK_FILE;
use ::index::read_index_build_facts;
use std::path::Path;
use super::status_facts::StatusFacts;
use ::store::location::index_dir_in;
use ::store::{StateRead, StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::server_core::projects::StatusProject;
use ::tool_support::completeness::read_one_state_counted;
use ::tool_support::project::stat_index;

pub(super) fn read_facts(
    project: &StatusProject,
    project_path: &Path,
    folder: Option<&str>,
) -> Result<StateRead<StatusFacts>, OpenFailure> {
    let index_path = index_dir_in(project_path, folder);
    let read = |project: &StatusProject| -> Result<StatusFacts, StoreError> {
        let store = &project.store;
        let facts = StatusFacts {
            index_path: index_path.clone(),
            db_bytes: stat_index(&project.db_path).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            rebuild_in_progress: is_rebuild_in_progress_at_path(
                project_path,
                &index_path.join(REBUILD_LOCK_FILE),
                folder,
                || read_index_identity_at_database(&project.db_path),
            ),
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.to_path_buf(),
            ..Default::default()
        };
        let facts = with_sidecar_presence(facts, project);
        Ok(with_build_facts(facts, read_index_build_facts(store)?, store.last_indexed_at()?))
    };
    let (outcome, waiting) = read_one_state_counted(&project.store, |_| read(project)).map_err(|error| {
        if error.is_busy() {
            return OpenFailure::Busy;
        }
        if let (StoreError::StaleLayer { .. }, Err(StoreError::StaleLayer { layer, .. })) =
            (&error, project.store.revision())
        {
            if let Ok(StateRead::Read { states, .. } | StateRead::Unsettled { states }) =
                project.store.read_one_state(|_| Ok(()))
            {
                return OpenFailure::StaleLayer(::tool_support::handlers::stale_layer_answer(&layer, states, false));
            }
        }
        OpenFailure::Error(error.to_string())
    })?;
    Ok(match outcome {
        StateRead::Read { value, states } => StateRead::Read {
            value: StatusFacts { waiting_references: waiting, ..value },
            states,
        },
        StateRead::Unsettled { .. } => outcome,
    })
}

use super::status_lineage_rows;
use crate::projects::StatusLineageRead;
use ::repo_state::Vcs;
use ::store::registry::RegistryState;
use std::path::Path;

pub fn status_lineage_read_of(
    vcs: &dyn Vcs,
    state: Option<&RegistryState>,
    root: &Path,
    folder: Option<&str>,
) -> StatusLineageRead {
    state
        .and_then(|state| status_lineage_rows(vcs, state, root, folder))
        .map_or(StatusLineageRead::NotRead, StatusLineageRead::Read)
}

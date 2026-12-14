//! `select_index_root_for_call_in`: the shared index selection for the data folder a CLI request names.

use super::nearest_index_root_in;
use std::path::{Path, PathBuf};

/// `select_index_root_for_call` for the data folder `folder` names (a CLI request's raw `CCTING_DIR`): every
/// index pick looks for an index initialized in that folder. `None` resolves per root, as the store's default
/// folder, never from the server's own environment.
pub fn select_index_root_for_call_in(
    probe: &dyn root_api::RootProbe,
    project_path: &Path,
    has_builder: bool,
    folder: Option<&str>,
) -> Option<PathBuf> {
    let real = probe.canonical(project_path);
    let mut candidate = nearest_index_root_in(probe, &real, folder)?;
    if let Some(git_root) = probe.marker_root(&real) {
        if candidate != git_root && candidate.starts_with(&git_root) {
            candidate = nearest_index_root_in(probe, &git_root, folder)?;
        }
        if has_builder && git_root != candidate && git_root.starts_with(&candidate) {
            return probe.not_nested(&real, &candidate).then_some(candidate);
        }
    }
    Some(candidate)
}

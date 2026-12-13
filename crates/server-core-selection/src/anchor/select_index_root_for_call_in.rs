//! `select_index_root_for_call_in`: the shared index selection for the data folder a CLI request names.

use super::select_index_root_with_git::select_index_root_with_git;
use ::shared::git::default_vcs;
use std::path::{Path, PathBuf};

/// `select_index_root_for_call` for the data folder `folder` names (a CLI request's raw `CCTING_DIR`): every
/// index pick looks for an index initialized in that folder. `None` resolves per root, as the store's default
/// folder, never from the server's own environment.
pub fn select_index_root_for_call_in(
    project_path: &Path,
    has_builder: bool,
    folder: Option<&str>,
) -> Option<PathBuf> {
    select_index_root_with_git(&default_vcs(), project_path, has_builder, folder)
}

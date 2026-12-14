//! The fork's shared index selection for calls with or without an index builder.

use super::select_index_root_for_call_in;
use super::server_data_folder;
use std::path::{Path, PathBuf};

/// Selects an initialized project root by the real location of `project_path`, preserving any missing tail, in
/// the data folder the server's own `CCTING_DIR` names (`server_data_folder`).
/// In both contexts a subproject index below a git root is skipped in favor of the nearest index at or
/// above that root. Without a builder an ancestor's index may stand, even across a repository boundary.
/// With a builder, a candidate above a `.git` entry must belong to the same repository: a nested or
/// unknown git verdict selects nothing. A linked worktree may still borrow its own repository's index.
/// Only that boundary check runs git; ordinary calls use the shared schema-aware initialization probe.
pub fn select_index_root_for_call(probe: &dyn root_api::RootProbe, project_path: &Path, has_builder: bool) -> Option<PathBuf> {
    select_index_root_for_call_in(probe, project_path, has_builder, server_data_folder().as_deref())
}

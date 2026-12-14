//! The inside/outside rule of the repo anchor.

use root_api::RepoAnchor;
use std::path::Path;

/// True when `path` (absolute) belongs to the repository `anchor` answers for.
///
/// In a repository: the same git common dir. Every linked worktree shares the main checkout's, while a nested
/// repository or submodule has its own, so it is outside even though it sits under the anchor's directory.
/// Outside git there is no repository to share, so the anchor is the launch directory and its subtree,
/// compared in canonical form (a link inside it that points outside is outside).
pub fn is_inside_anchor(probe: &dyn root_api::RootProbe, anchor: &RepoAnchor, path: &Path) -> bool {
    match &anchor.common_dir {
        Some(common_dir) => probe.common_dir(path).as_ref() == Some(common_dir),
        None => probe.canonical(path).starts_with(&anchor.root),
    }
}

//! The inside/outside rule of the repo anchor.

use tool_protocol::RepoAnchor;
use vcs_worktree::canonical_with_missing_tail;
use vcs_worktree::common_dir as checkout_store;
use vcs_worktree::is_same_or_below;
use std::path::Path;

/// True when `path` (absolute) belongs to the repository `anchor` answers for.
///
/// In a repository: the same git common dir. Every linked worktree shares the main checkout's, while a nested
/// repository or submodule has its own, so it is outside even though it sits under the anchor's directory.
/// Outside git there is no repository to share, so the anchor is the launch directory and its subtree,
/// compared in canonical form (a link inside it that points outside is outside).
pub fn is_inside_anchor(anchor: &RepoAnchor, path: &Path) -> bool {
    match &anchor.common_dir {
        Some(common_dir) => checkout_store(&shared_git::default_vcs(), path).as_ref() == Some(common_dir),
        None => is_same_or_below(&anchor.root, &canonical_with_missing_tail(path)),
    }
}

//! `is_partial_folder`: whether an index root holds only part of its repository.

use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs};

use crate::jj_sparse_prefixes;

/// Whether the working copy at `root` (the index root itself; no walk up to a parent) is sparse, so its index
/// covers only part of the repository. A jj working copy (`.jj/working_copy/tree_state` present) decides on its
/// own: partial when its sparse prefixes are a non-empty list without `""` (a full workspace records `[""]`), and
/// not partial when the file cannot be read or decoded. Otherwise git decides, for a folder holding a repository
/// entry of its own (`Vcs::own_repository` is `Embedded` or `OtherWorkingCopy`): partial when its index holds an
/// entry marked skip-worktree (`Vcs::is_sparse`), so a sparse checkout whose patterns cover every path answers false.
/// The own-repository check comes first because `is_sparse` on a folder with no `.git` of its own answers from the
/// enclosing repository. Any error answers false. Cost per call, uncached: a stat of the folder's entry, then for a
/// git folder of its own one read of its index file (no git run when ccvcslib reads the index itself); a jj working
/// copy one read of `tree_state` (about 1 MB for 13k files). `is_partial_index` caches the answer per index state.
pub fn is_partial_folder(vcs: &dyn Vcs, sources: &dyn source_api::SourceRead, root: &Path) -> bool {
    let tree_state = root.join(".jj/working_copy/tree_state");
    if !sources.exists(&tree_state) {
        return matches!(vcs.own_repository(root), Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy))
            && vcs.is_sparse(root).unwrap_or(false);
    }
    sources.read_unbounded_source(&tree_state)
        .ok()
        .and_then(|bytes| jj_sparse_prefixes(&bytes))
        .is_some_and(|prefixes| !prefixes.is_empty() && !prefixes.iter().any(String::is_empty))
}

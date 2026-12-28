use ::repo_state::lineage_has_layers;
use ::shared::git::{canonical_with_missing_tail, default_vcs, git_root_by_stat};
use std::path::Path;

pub(super) fn levels_in_layered_checkout(start: &Path) -> usize {
    git_root_by_stat(start)
        .filter(|root| lineage_has_layers(&default_vcs(), root))
        .and_then(|root| canonical_with_missing_tail(start).ancestors().position(|dir| dir == root))
        .map_or(usize::MAX, |depth| depth + 1)
}

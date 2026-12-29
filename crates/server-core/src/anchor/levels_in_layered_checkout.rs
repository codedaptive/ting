use ::repo_state::lineage_has_layers;
use ::shared::git::{canonical_with_missing_tail, default_vcs, git_root_by_stat};
use std::path::Path;

pub fn levels_in_layered_checkout(start: &Path) -> usize {
    let Some(root) = git_root_by_stat(start).filter(|root| lineage_has_layers(&default_vcs(), root))
    else {
        return usize::MAX;
    };
    start
        .ancestors()
        .take_while(|dir| canonical_with_missing_tail(dir).starts_with(&root))
        .count()
}

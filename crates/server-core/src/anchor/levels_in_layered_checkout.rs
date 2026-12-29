use super::levels_below_root;
use ::repo_state::lineage_has_layers;
use ::shared::git::{default_vcs, git_root_by_stat};
use std::path::Path;

pub fn levels_in_layered_checkout(start: &Path) -> usize {
    let Some(root) = git_root_by_stat(start).filter(|root| lineage_has_layers(&default_vcs(), root))
    else {
        return usize::MAX;
    };
    levels_below_root(start, &root)
}

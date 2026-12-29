use super::levels_below_git_root;
use ::repo_state::lineage_has_layers;
use ::shared::git::{default_vcs, git_root_by_stat};
use std::path::Path;

pub fn levels_in_layered_checkout(start: &Path) -> usize {
    if git_root_by_stat(start).is_some_and(|root| lineage_has_layers(&default_vcs(), &root)) {
        levels_below_git_root(start)
    } else {
        usize::MAX
    }
}

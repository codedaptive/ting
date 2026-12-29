use super::levels_below_root;
use ::shared::git::git_root_by_stat;
use std::path::Path;

pub fn levels_below_git_root(start: &Path) -> usize {
    git_root_by_stat(start).map_or(usize::MAX, |root| levels_below_root(start, &root))
}

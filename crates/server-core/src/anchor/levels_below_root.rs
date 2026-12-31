use ::shared::git::canonical_with_missing_tail;
use std::path::Path;

pub fn levels_below_root(start: &Path, root: &Path) -> usize {
    start
        .ancestors()
        .take_while(|dir| canonical_with_missing_tail(dir).starts_with(root))
        .count()
}

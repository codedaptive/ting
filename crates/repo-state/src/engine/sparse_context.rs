use std::path::{Path, PathBuf};

use super::root_prefix;
use crate::Vcs;

pub(super) fn sparse_context<V: Vcs + ?Sized>(vcs: &V, root: &Path) -> (PathBuf, String) {
    root_prefix(vcs, root).unwrap_or_else(|| (root.to_owned(), String::new()))
}

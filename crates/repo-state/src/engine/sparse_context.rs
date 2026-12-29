use std::path::{Path, PathBuf};

use super::{root_top_of, RootTop};
use crate::Vcs;

pub fn sparse_context<V: Vcs + ?Sized>(vcs: &V, root: &Path) -> Option<(PathBuf, String)> {
    match root_top_of(vcs, root) {
        RootTop::Held => Some((root.to_owned(), String::new())),
        RootTop::Under { top, prefix } => Some((top, prefix)),
        RootTop::Unknown => None,
    }
}

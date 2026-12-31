use std::path::{Path, PathBuf};

use super::{root_top_of, RootTop};
use crate::Vcs;

pub fn root_prefix<V: Vcs + ?Sized>(vcs: &V, root: &Path) -> Option<(PathBuf, String)> {
    match root_top_of(vcs, root) {
        RootTop::Under { top, prefix } => Some((top, prefix)),
        _ => None,
    }
}

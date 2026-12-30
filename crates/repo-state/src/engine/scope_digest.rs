use std::path::Path;

use super::try_scope_digest;
use crate::Vcs;

pub fn scope_digest(vcs: &dyn Vcs, root: &Path) -> String {
    try_scope_digest(vcs, root).unwrap_or_default()
}

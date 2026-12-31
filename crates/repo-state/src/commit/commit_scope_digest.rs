use std::path::Path;

use super::try_commit_scope_digest;
use crate::{Revision, Vcs};

pub fn commit_scope_digest(vcs: &dyn Vcs, dir: &Path, commit: &Revision) -> String {
    try_commit_scope_digest(vcs, dir, commit).unwrap_or_default()
}

use std::path::Path;

use crate::engine::scope_digest_reading;
use crate::{Revision, Vcs};

pub fn commit_scope_digest(vcs: &dyn Vcs, dir: &Path, commit: &Revision) -> String {
    scope_digest_reading(vcs, dir, &|name| vcs.file_bytes_at_revision(dir, commit, name).ok().flatten())
}

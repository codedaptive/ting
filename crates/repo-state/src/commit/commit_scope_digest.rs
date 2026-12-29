use std::path::Path;

use super::{commit_scope_digest_with_facts, commit_scope_rules};
use crate::{Revision, Vcs};

pub fn commit_scope_digest(vcs: &dyn Vcs, dir: &Path, commit: &Revision) -> String {
    commit_scope_digest_with_facts(&commit_scope_rules(vcs, dir), |name| {
        vcs.file_bytes_at_revision(dir, commit, name).ok().flatten()
    })
}

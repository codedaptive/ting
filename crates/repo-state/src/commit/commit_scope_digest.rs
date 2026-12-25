use std::path::Path;

use crate::engine::scope_digest_reading;
use crate::{Revision, Vcs};

pub fn commit_scope_digest(vcs: &dyn Vcs, dir: &Path, commit: &Revision) -> String {
    let repository_exclude = is_common_dir(dir).then(|| dir.join("info").join("exclude"));
    scope_digest_reading(
        vcs,
        dir,
        &|name| vcs.file_bytes_at_revision(dir, commit, name).ok().flatten(),
        repository_exclude.as_deref(),
    )
}

fn is_common_dir(dir: &Path) -> bool {
    !dir.join(".git").exists() && dir.join("HEAD").is_file() && dir.join("objects").is_dir()
}

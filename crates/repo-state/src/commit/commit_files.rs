use std::collections::BTreeMap;
use std::path::Path;

use super::list_commit::list_commit;
use crate::{Revision, Vcs, VcsError};

pub fn commit_files(vcs: &dyn Vcs, dir: &Path, commit: &Revision) -> Result<BTreeMap<String, String>, VcsError> {
    Ok(list_commit(vcs, dir, commit)?.content_ids())
}

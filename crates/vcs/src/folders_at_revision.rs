use std::collections::BTreeSet;
use std::path::Path;

use crate::{Revision, Vcs, VcsError};

pub fn folders_at_revision(
    vcs: &dyn Vcs,
    dir: &Path,
    revision: &Revision,
) -> Result<BTreeSet<String>, VcsError> {
    let mut folders = BTreeSet::new();
    for entry in vcs.files_at_revision(dir, revision)? {
        let mut path = entry.path.as_str();
        while let Some((parent, _)) = path.rsplit_once('/') {
            if !folders.insert(parent.to_owned()) {
                break;
            }
            path = parent;
        }
    }
    Ok(folders)
}

use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::materialize_commit::materialize_commit;
use super::scope_paths::scope_paths;
use crate::{Revision, Vcs, VcsError};

pub fn commit_scope_paths(
    vcs: &dyn Vcs,
    dir: &Path,
    commit: &Revision,
    rule_files: &[PathBuf],
    scratch: &Path,
    max_file_bytes: u64,
) -> Result<BTreeSet<String>, VcsError> {
    let paths = materialize_commit(vcs, dir, commit, scratch, max_file_bytes).map(|_| scope_paths(rule_files, scratch));
    match std::fs::remove_dir_all(scratch) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(VcsError::Failed(format!("could not remove {}: {error}", scratch.display()).into()))
        }
        _ => paths,
    }
}

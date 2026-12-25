use std::path::{Path, PathBuf};

use super::tree_scope::tree_scope;
use crate::{Revision, Vcs, VcsError};
use ::source_files::{load_scan_config, ScanConfig, ScopeIgnore, PROJECT_CONFIG_FILENAME};

pub fn commit_tree_scope(
    vcs: &dyn Vcs,
    dir: &Path,
    commit: &Revision,
    rule_files: &[PathBuf],
    scratch: &Path,
) -> Result<(ScanConfig, ScopeIgnore), VcsError> {
    let failed = |error: std::io::Error| VcsError::Failed(format!("could not write {}: {error}", scratch.display()).into());
    std::fs::create_dir_all(scratch).map_err(failed)?;
    let written = [PROJECT_CONFIG_FILENAME, ".gitignore"].into_iter().try_for_each(|name| {
        match vcs.file_bytes_at_revision(dir, commit, name)? {
            Some(bytes) => std::fs::write(scratch.join(name), bytes).map_err(failed),
            None => Ok(()),
        }
    });
    let scope = written.map(|()| {
        let scan = load_scan_config(scratch);
        let scope = tree_scope(rule_files, scratch, &scan);
        (scan, scope)
    });
    std::fs::remove_dir_all(scratch).map_err(failed)?;
    scope
}

use std::path::Path;

use ::source_files::PROJECT_CONFIG_FILENAME;

use super::is_common_dir::is_common_dir;
use super::{commit_scope_digest_with_facts, commit_scope_rules};
use crate::{Revision, Vcs, VcsError};

pub fn try_commit_scope_digest(vcs: &dyn Vcs, dir: &Path, commit: &Revision) -> Result<String, VcsError> {
    let rules = commit_scope_rules(vcs, dir)?;
    let mut config = scope_file(vcs, dir, commit, PROJECT_CONFIG_FILENAME)?;
    let mut ignore = scope_file(vcs, dir, commit, ".gitignore")?;
    Ok(commit_scope_digest_with_facts(&rules, |name| {
        if name == PROJECT_CONFIG_FILENAME { config.take() } else { ignore.take() }
    }))
}

fn scope_file(vcs: &dyn Vcs, dir: &Path, commit: &Revision, name: &str) -> Result<Option<Vec<u8>>, VcsError> {
    if !is_common_dir(dir) {
        return vcs.file_bytes_at_revision(dir, commit, name);
    }
    let Some(entry) = vcs.tree_entry(dir, commit, Path::new(name))? else {
        return Ok(None);
    };
    let [bytes] = <[Vec<u8>; 1]>::try_from(vcs.stored_contents(dir, &[entry.id.0])?).map_err(|answered| {
        VcsError::Failed(format!("{} stored contents answered for {name}, not 1", answered.len()).into())
    })?;
    Ok(Some(bytes))
}

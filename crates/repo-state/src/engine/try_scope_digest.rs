use std::path::Path;

use ::source_files::PROJECT_CONFIG_FILENAME;

use crate::commit::{commit_scope_digest_with_facts, read_scope_file, scope_rules};
use crate::{Vcs, VcsError};

pub fn try_scope_digest(vcs: &dyn Vcs, root: &Path) -> Result<String, VcsError> {
    let rules = scope_rules(vcs, root, None)?;
    let mut config = read_scope_file(&root.join(PROJECT_CONFIG_FILENAME))?;
    let mut ignore = read_scope_file(&root.join(".gitignore"))?;
    Ok(commit_scope_digest_with_facts(&rules, |name| {
        if name == PROJECT_CONFIG_FILENAME {
            config.take()
        } else {
            ignore.take()
        }
    }))
}

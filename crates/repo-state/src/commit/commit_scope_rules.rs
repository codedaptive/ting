use std::path::Path;

use super::is_common_dir::is_common_dir;
use super::scope_rules;
use crate::{Vcs, VcsError};

pub fn commit_scope_rules(vcs: &dyn Vcs, dir: &Path) -> Result<String, VcsError> {
    let exclude = is_common_dir(dir).then(|| dir.join("info").join("exclude"));
    scope_rules(vcs, dir, exclude)
}

use std::path::{Path, PathBuf};

use super::is_common_dir::is_common_dir;
use crate::{Vcs, VcsError};

pub fn repository_rule_files(vcs: &dyn Vcs, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let mut rules = vcs.ignore_rule_files(dir)?;
    let exclude = dir.join("info").join("exclude");
    if is_common_dir(dir) && !rules.contains(&exclude) {
        rules.insert(0, exclude);
    }
    Ok(rules)
}

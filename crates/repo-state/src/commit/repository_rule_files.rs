use std::path::{Path, PathBuf};

use super::is_common_dir::is_common_dir;
use crate::Vcs;

pub fn repository_rule_files(vcs: &dyn Vcs, dir: &Path) -> Vec<PathBuf> {
    let mut rules = vcs.ignore_rule_files(dir).unwrap_or_default();
    let exclude = dir.join("info").join("exclude");
    if is_common_dir(dir) && !rules.contains(&exclude) {
        rules.insert(0, exclude);
    }
    rules
}

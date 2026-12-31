use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::rule_files_vcs::RuleFilesVcs;
use ::source_files::{load_scan_config, scan_directory_with, DiskFileSource};

pub fn scope_paths(rule_files: &[PathBuf], root: &Path) -> BTreeSet<String> {
    let scan = load_scan_config(root);
    scan_directory_with(&RuleFilesVcs { rules: rule_files }, &DiskFileSource, root, &scan, None, None).into_iter().collect()
}

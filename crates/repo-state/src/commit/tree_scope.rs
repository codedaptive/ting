use std::path::{Path, PathBuf};

use super::rule_files_vcs::RuleFilesVcs;
use ::source_files::{build_scope_ignore_with, DiskFileSource, ScanConfig, ScopeIgnore};

pub fn tree_scope(rule_files: &[PathBuf], tree: &Path, scan: &ScanConfig) -> ScopeIgnore {
    build_scope_ignore_with(&RuleFilesVcs { rules: rule_files }, &DiskFileSource, tree, scan, Some(&[]))
}

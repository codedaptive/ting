use std::collections::HashSet;
use std::path::Path;

use super::pruned_scope::PrunedScope;
use crate::discover::{collect_included_files_with, ScanConfig};

pub fn collect_included_files(root: &Path, config: &ScanConfig) -> Vec<String> {
    collect_included_files_with(&crate::DiskFileSource, root, config, &PrunedScope::default(), &mut HashSet::new(), None)
}

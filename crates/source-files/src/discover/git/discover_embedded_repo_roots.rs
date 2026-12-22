use std::path::Path;

use crate::discover::discover_embedded_repo_roots_with;
use crate::discover::ScanConfig;
use shared::git::default_vcs;

pub fn discover_embedded_repo_roots(root: &Path, config: &ScanConfig) -> Vec<String> {
    discover_embedded_repo_roots_with(&default_vcs(), &crate::DiskFileSource, root, config)
}

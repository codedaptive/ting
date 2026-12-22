use std::path::Path;

use crate::discover::build_scope_ignore_with;
use crate::discover::ScanConfig;
use crate::discover::ScopeIgnore;
use shared::git::default_vcs;

pub fn build_scope_ignore(root: &Path, config: &ScanConfig, embedded_roots: Option<&[String]>) -> ScopeIgnore {
    build_scope_ignore_with(&default_vcs(), &crate::DiskFileSource, root, config, embedded_roots)
}

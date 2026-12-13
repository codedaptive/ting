//! `build_scope_ignore`: the workspace-scope matcher for a root.

use std::path::Path;

use crate::build_scope_ignore_with::build_scope_ignore_with;
use source_files_paths::ScanConfig;
use crate::scope_ignore::ScopeIgnore;
use shared::git::default_vcs;

/// The fork's `buildScopeIgnore`, its listings asked of git. `embedded_roots` are the embedded repo roots when the
/// caller already knows them; with `None` they are discovered here.
pub fn build_scope_ignore(root: &Path, config: &ScanConfig, embedded_roots: Option<&[String]>) -> ScopeIgnore {
    build_scope_ignore_with(&default_vcs(), root, config, embedded_roots)
}

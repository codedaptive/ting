//! `build_scope_ignore`: the workspace-scope matcher for a root.

use std::path::Path;

use crate::build_scope_ignore_with::build_scope_ignore_with;
use shared_git::default_vcs;
use shared_model::ScanConfig;
use source_model::ScopeIgnore;

/// The fork's `buildScopeIgnore`, its listings asked of git. `embedded_roots` are the embedded repo roots when the
/// caller already knows them; with `None` they are discovered here.
pub fn build_scope_ignore(root: &Path, config: &ScanConfig, embedded_roots: Option<&[String]>) -> ScopeIgnore {
    build_scope_ignore_with(&default_vcs(), root, config, embedded_roots)
}

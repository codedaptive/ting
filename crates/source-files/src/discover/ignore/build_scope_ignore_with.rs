use std::path::Path;

use crate::discover::{build_scope_ignore_listed, list_git_ignored_directories, ScanConfig, ScopeIgnore};
use ::shared::FileSource;
use ccvcslib::Vcs;

pub fn build_scope_ignore_with(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    embedded_roots: Option<&[String]>,
) -> ScopeIgnore {
    build_scope_ignore_listed(
        vcs,
        files,
        root,
        config,
        embedded_roots,
        list_git_ignored_directories(vcs, root).unwrap_or_default(),
    )
}

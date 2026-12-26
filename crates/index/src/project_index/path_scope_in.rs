use std::path::Path;

use crate::ScopeVerdict;
use ::repo_state::HeldVerdict;
use ::source_files::build_scope_ignore;
use ::watcher::project_index::{project_scan_config, project_scan_config_in};

pub fn path_scope_in(root: &Path, paths: &[String], folder: Option<&str>) -> Vec<ScopeVerdict> {
    if paths.is_empty() {
        return Vec::new();
    }
    let scan = match folder {
        Some(name) => project_scan_config_in(root, name),
        None => project_scan_config(root, None),
    };
    let scope = build_scope_ignore(root, &scan, None);
    let vcs = ::shared::git::default_vcs();
    let held = ::repo_state::held_in_folder(&vcs, root);
    paths
        .iter()
        .map(|path| match held(path) {
            HeldVerdict::NotHeld => ScopeVerdict::LeftOut,
            HeldVerdict::Unknown => ScopeVerdict::SparseUnread,
            HeldVerdict::Held => {
                ScopeVerdict::of(&::source_files::DiskFileSource, path, root, Some(&scan.overrides), &scope)
            }
        })
        .collect()
}

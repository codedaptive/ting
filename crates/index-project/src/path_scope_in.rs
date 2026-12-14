//! `path_scope_in`: the scope reading of named paths for the index kept in a folder. Lead allowance: no sibling
//! test, since `build_scope_ignore` runs git. Integration tests prove it: both arms by
//! `zit_named_index_folder_excludes_embedded_repo_from_scope_rules`
//! (`crates/tessera/tests/sync/index_sync_project_with_store.rs`), and the default folder through `guard_paths` by
//! `zit_refused_paths_leave_the_store_unchanged` (`crates/tessera/tests/sync/builder_sync_paths.rs`).

use std::path::Path;

use index_changes::ScopeVerdict;
use source_api::SourceIgnore;
use ::watcher_scope::project_index::{project_scan_config, project_scan_config_in};

/// One verdict per root-relative path of `paths`, in order, by `ScopeVerdict::of`, the test `sync_paths` applies to
/// a named path: the project's scan config loaded from `root` (with `index_folder` set to `folder` when one is named,
/// `project_scan_config_in`; else the default folder) and one scope matcher built from it. An empty `paths` answers
/// at once, building neither.
pub fn path_scope_in(root: &Path, paths: &[String], folder: Option<&str>) -> Vec<ScopeVerdict> {
    if paths.is_empty() {
        return Vec::new();
    }
    let scan = match folder {
        Some(name) => project_scan_config_in(root, name),
        None => project_scan_config(root, None),
    };
    let scope = source_files::DiskSource.build_scope_ignore(root, &scan, None);
    paths.iter().map(|path| ScopeVerdict::of(&source_files::DiskSource, path, root, Some(&scan.overrides), &scope)).collect()
}

//! `workspace_targets_of`: where an import of a project package lands.

use super::match_package::directory_with_subpath;
use super::match_package::match_package;
use super::package_entries::WorkspaceImportTargets;
use super::package_entries::WorkspacePackages;
use super::exported_targets::exported_targets;
use super::package_entries::PackageEntries;

/// What the package's manifest declares for the import (a bare ohpm member's entry file, else its `exports` entry and
/// `main`-style fields) and the directory form of the import. `None` when no package name matches. (The fork's
/// `workspaceImportTargets`.)
pub fn workspace_targets_of(
    import_path: &str,
    ws: &WorkspacePackages,
    from_file: Option<&str>,
) -> Option<WorkspaceImportTargets> {
    let (name, dir) = match_package(import_path, ws, from_file)?;
    let subpath = &import_path[name.len()..];
    let ohpm = if subpath.is_empty() {
        ws.entry_by_name.get(&name)
    } else {
        None
    };
    let declared = match ohpm {
        Some(entry) => vec![entry.clone()],
        None => declared_entries(ws.entries_by_dir.get(&dir), subpath),
    };
    Some(WorkspaceImportTargets {
        declared,
        directory: directory_with_subpath(&dir, subpath),
        package_dir: dir,
    })
}

/// The targets declared for `subpath` (`""` or `/widgets`), best first: its `exports` entry, then, for the package
/// root, its `main`-style fields, without repeats.
pub(super) fn declared_entries(entries: Option<&PackageEntries>, subpath: &str) -> Vec<String> {
    let Some(entries) = entries else {
        return Vec::new();
    };
    let mut out = entries
        .exports
        .as_deref()
        .map_or_else(Vec::new, |e| exported_targets(e, &format!(".{subpath}")));
    if subpath.is_empty() {
        for target in entries.main.iter().flatten() {
            if !out.contains(target) {
                out.push(target.clone());
            }
        }
    }
    out
}

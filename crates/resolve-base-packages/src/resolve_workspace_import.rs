//! `resolve_workspace_import`: rewrite a workspace import to a project path.

use super::match_package::directory_with_subpath;
use super::match_package::match_package;
use super::package_entries::WorkspacePackages;

/// Rewrites a bare workspace import to a project-relative path WITHOUT an extension (the caller applies extension and
/// index resolution): `@scope/ui/widgets` becomes `packages/ui/widgets`; the bare package name becomes its directory,
/// or the ohpm entry its manifest names. `from_file` sees the path dependencies the manifests above it declare.
/// `None` when no package name matches.
pub fn resolve_workspace_import(
    import_path: &str,
    ws: &WorkspacePackages,
    from_file: Option<&str>,
) -> Option<String> {
    let (name, dir) = match_package(import_path, ws, from_file)?;
    let subpath = &import_path[name.len()..];
    if subpath.is_empty() {
        if let Some(entry) = ws.entry_by_name.get(&name) {
            return Some(entry.clone());
        }
    }
    Some(directory_with_subpath(&dir, subpath))
}

//! `match_package`: the package an import path names.

use super::package_entries::WorkspacePackages;
use resolve_base_paths::dir_of;

/// The path dependency the nearest declaring manifest above `from_file` maps `import_path` to.
fn scoped_package(
    import_path: &str,
    ws: &WorkspacePackages,
    from_file: Option<&str>,
) -> Option<(String, String)> {
    let mut dir = dir_of(from_file?);
    loop {
        if let Some(names) = ws.scoped_by_name.get(dir) {
            if let Some(name) = longest_name(import_path, names.keys()) {
                return Some((name.clone(), names[name].clone()));
            }
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir_of(dir);
    }
}

/// The package an import names, as (name, directory): a path dependency of the nearest manifest above `from_file` that
/// declares a matching name, else a workspace member or a root path dependency; the longest name wins.
pub(super) fn match_package(
    import_path: &str,
    ws: &WorkspacePackages,
    from_file: Option<&str>,
) -> Option<(String, String)> {
    if let Some(scoped) = scoped_package(import_path, ws, from_file) {
        return Some(scoped);
    }
    let name = longest_name(import_path, ws.by_name.keys())?;
    Some((name.clone(), ws.by_name[name].clone()))
}

/// The longest name that is `import_path` or a prefix of it ending at a `/`, so `@scope/ui/core` prefers a
/// `@scope/ui/core` package over a `@scope/ui` one when both exist.
pub(super) fn longest_name<'a>(
    import_path: &str,
    names: impl Iterator<Item = &'a String>,
) -> Option<&'a String> {
    names
        .filter(|name| {
            import_path == name.as_str()
                || import_path
                    .strip_prefix(name.as_str())
                    .is_some_and(|r| r.starts_with('/'))
        })
        .max_by_key(|name| name.len())
}

/// Joins a package directory and an import's subpath, collapsing repeated slashes.
pub(super) fn directory_with_subpath(dir: &str, subpath: &str) -> String {
    let mut joined = format!("{dir}{subpath}");
    while joined.contains("//") {
        joined = joined.replace("//", "/");
    }
    joined
}

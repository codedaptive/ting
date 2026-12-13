//! `relative_path`: a path below the root as the watcher names it.

use std::path::{Component, Path};

/// `path` relative to `root`, `/`-separated (the form discovery and the index use); empty for the root itself and
/// for a path not below it.
pub fn relative_path(root: &Path, path: &Path) -> String {
    let Ok(rel) = path.strip_prefix(root) else {
        return String::new();
    };
    let parts: Vec<String> = rel
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    parts.join("/")
}

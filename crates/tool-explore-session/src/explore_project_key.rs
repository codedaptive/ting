//! Normalize a resolved project root without touching disk.
use std::path::{Component, PathBuf};
/// Resolves relative roots against cwd, collapses dot segments and folds case only on macOS/Windows.
/// An unavailable cwd makes bookkeeping unusable, never an explore failure.
pub fn explore_project_key(root: &str) -> Option<String> {
    if root.is_empty() {
        return None;
    }
    let absolute = std::path::absolute(root).ok()?;
    let mut normalized = PathBuf::new();
    for part in absolute.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    let key = normalized.to_string_lossy().into_owned();
    Some(if cfg!(any(target_os = "macos", target_os = "windows")) { key.to_lowercase() } else { key })
}

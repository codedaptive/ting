//! Refusal policy for indexes that would cover an entire home or filesystem. In shared so the builder can reach it
//! too; cli-index's `run_init` and `run_index` call it.

use crate::canonical_path;
use std::path::Path;

/// The fork's `unsafeIndexRootReason`. `home` is the caller's home directory, not the project's parent.
/// Successful canonicalization resolves symlinks; otherwise comparison is lexical. macOS and Windows ignore case.
/// A missing home still permits the filesystem-root refusal.
pub fn unsafe_index_root_reason(project_root: &Path, home: Option<&Path>) -> Option<&'static str> {
    let resolved = canonical_path(project_root);
    if resolved.parent().is_none() { return Some("the filesystem root"); }
    let home = canonical_path(home?);
    let normalise = |p: &Path| {
        let text = p.to_string_lossy().into_owned();
        if cfg!(any(target_os = "macos", target_os = "windows")) { text.to_lowercase() } else { text }
    };
    let root = normalise(&resolved);
    let home = normalise(&home);
    if root == home { return Some("your home directory"); }
    let prefix = format!("{root}{}", std::path::MAIN_SEPARATOR);
    home.starts_with(&prefix).then_some("a parent of your home directory")
}

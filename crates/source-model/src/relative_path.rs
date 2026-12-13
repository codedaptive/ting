//! `relative_path`: a path below a root as a root-relative, `/`-separated string.

use std::path::Path;

use crate::normalize_path::normalize_path;

/// `abs` relative to `root`, with forward slashes, or `None` when it is the root itself or not below it (the fork's
/// `!rel || escapesRoot(rel)` guard).
pub fn relative_path(root: &Path, abs: &Path) -> Option<String> {
    let rel = normalize_path(&abs.strip_prefix(root).ok()?.to_string_lossy());
    (!rel.is_empty()).then_some(rel)
}

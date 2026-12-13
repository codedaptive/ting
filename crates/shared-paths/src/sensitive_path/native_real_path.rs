//! The folder a path really names, in its plain spelling.

use std::fs;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use super::strip_win32_namespace_prefix::strip_win32_namespace_prefix;

/// Fork src/utils.ts:277-283 (nativeRealPath): links followed, `None` when the path cannot be resolved.
/// `fs::canonicalize` on Windows returns the `\\?\` form, so there the prefix is stripped
/// (src/utils.ts:263-270). Elsewhere this is `fs::canonicalize` exactly.
pub(super) fn native_real_path(path: &Path) -> Option<PathBuf> {
    let real = fs::canonicalize(path).ok()?;
    #[cfg(windows)]
    let real = strip_win32_namespace_prefix(&real);
    Some(real)
}

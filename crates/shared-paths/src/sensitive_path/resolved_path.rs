//! Absolute lexical spelling for project-path checks.

use std::path::{Path, PathBuf};

use crate::resolve_path;

/// Fork src/utils.ts:350,370-371 uses path.resolve, before following links. A relative path resolves against the
/// current directory, or against `/` when that can't be read (as `server_core::anchor::nearest_index_root` does), so the
/// sensitive-folder check always runs instead of passing a path it could not place.
pub(super) fn resolved_path(path: &Path) -> PathBuf {
    let base = if path.is_absolute() {
        PathBuf::from("/")
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
    };
    resolve_path(&base, path)
}

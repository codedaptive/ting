//! `sidecar_opening_text`: the error text for a sidecar file that failed to open.

use std::fmt::Display;
use std::path::Path;

/// The error text when opening the sidecar file at `path` failed with `err`.
pub fn sidecar_opening_text(path: &Path, err: impl Display) -> String {
    format!("search sidecar: opening {}: {err}", path.display())
}

/// The error text when the sidecar file at `path` cannot be opened because its path is not UTF-8 (the Kit takes a
/// path as a string).
pub fn sidecar_not_utf8_text(path: &Path) -> String {
    format!("search sidecar: {} is not UTF-8", path.display())
}

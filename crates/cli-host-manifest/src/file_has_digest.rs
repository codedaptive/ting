//! `file_has_digest`: whether a path is still the regular file install recorded.

use super::content_digest::content_digest;
use std::path::Path;

/// True when `path` is a regular file (not a symlink) whose content digest is `digest`; false when it is anything
/// else, or when no digest is given (nothing recorded counts as changed). A regular file that cannot be opened or
/// read is an error; each caller decides whether that means changed or stop.
pub fn file_has_digest(path: &Path, digest: Option<&str>) -> Result<bool, String> {
    let Some(recorded) = digest else { return Ok(false) };
    if !std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file()) {
        return Ok(false);
    }
    let found = std::fs::File::open(path).and_then(|mut file| content_digest(&mut file));
    found.map(|found| found == recorded).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

//! One `--focus` directory, normalised relative to the repository root.

use super::FocusArgError;

/// `raw` (a directory relative to the repository root) normalised: posix separators, `.` segments and doubled
/// slashes collapsed, `..` resolved against the segments before it, no trailing slash; `.` for the whole
/// repository (and for the empty string). Refused, naming `raw`: an absolute path (posix or drive letter) and
/// one that leaves the root. As the fork's `normaliseOne` (Node's `path.posix.normalize`).
pub fn normalise_focus_entry(raw: &str) -> Result<String, FocusArgError> {
    let slashed = raw.replace('\\', "/");
    let bytes = slashed.as_bytes();
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    if slashed.starts_with('/') || drive {
        return Err(FocusArgError(format!(
            "--focus {raw} is an absolute path; give a directory relative to the repository root"
        )));
    }
    let mut segments: Vec<&str> = Vec::new();
    for segment in slashed.split('/') {
        match segment {
            "" | "." => {}
            // A `..` with nothing to cancel is kept: it means the path leaves the root, refused below.
            ".." if segments.last().is_some_and(|s| *s != "..") => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    if segments.first() == Some(&"..") {
        return Err(FocusArgError(format!(
            "--focus {raw} leaves the repository root; give a directory inside it"
        )));
    }
    if segments.is_empty() {
        return Ok(".".to_string());
    }
    Ok(segments.join("/"))
}

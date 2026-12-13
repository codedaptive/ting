//! `posix_dirname`: Node's `path.posix.dirname(p)`, for the path scorers.

/// Everything before the last segment of `path`, by Node's algorithm: trailing slashes ignored, `.` when there is
/// no directory, `/` for a root-level path, `//` when the path starts with two slashes and has no other.
pub(super) fn posix_dirname(path: &str) -> &str {
    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return ".";
    }
    let has_root = bytes[0] == b'/';
    let mut end = None;
    let mut matched_slash = true;
    for i in (1..bytes.len()).rev() {
        if bytes[i] == b'/' {
            if !matched_slash {
                end = Some(i);
                break;
            }
        } else {
            matched_slash = false;
        }
    }
    match end {
        None if has_root => "/",
        None => ".",
        Some(1) if has_root => "//",
        Some(end) => &path[..end],
    }
}

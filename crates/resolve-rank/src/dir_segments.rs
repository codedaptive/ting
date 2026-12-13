//! `dir_segments`: a file path's directory segments.

/// The directory segments of a `/`-separated path: everything before the file name (`a/b/c.ts` gives `a`, `b`).
pub(crate) fn dir_segments(path: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop();
    parts
}

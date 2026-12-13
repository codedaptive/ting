//! `normalize_path`: collapse `.`, `..` and `//` in a project-relative path.

/// Resolves `.`, `..` and empty segments of a `/`-separated path. A path that climbs above the root keeps its leading
/// `..` segments (`a/../../b` gives `../b`), as `path.relative` from the root would; `escapes_root` tests for that.
/// The root is `""`.
pub fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

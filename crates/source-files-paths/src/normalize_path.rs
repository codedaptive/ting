//! `normalize_path`: a path with forward slashes.

/// The fork's `normalizePath`: every backslash becomes `/`, so paths compare the same on every platform.
pub fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
}

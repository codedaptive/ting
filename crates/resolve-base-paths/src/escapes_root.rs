//! `escapes_root`: does a normalized project-relative path leave the project?

/// True for `..` and anything under it (`../x`); a folder merely named like `..generated` is inside the root.
pub fn escapes_root(path: &str) -> bool {
    path == ".." || path.starts_with("../")
}

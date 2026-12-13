//! `dir_of`: the directory part of a project-relative path.

/// The directory of a `/`-separated path: everything before the last `/`, `""` for a bare name (the root).
pub fn dir_of(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

//! `csharp_parent_dir`: the directory holding a project path.

/// The directory holding `path`, `None` for the project root: the fork's `path.posix.dirname`, with `.`, `` and `/`
/// taken as the root (`name-matcher.ts:8000`, `8086`).
pub(crate) fn csharp_parent_dir(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(dir, _)| dir).filter(|dir| !dir.is_empty() && *dir != ".")
}

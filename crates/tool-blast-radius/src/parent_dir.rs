//! `parent_dir`: the parent of a directory label.

/// The fork's `parentDir` (blast.ts:609-613): the parent directory of a directory label, with a trailing `/`,
/// or `""` at the top level.
pub fn parent_dir(dir: &str) -> String {
    let trimmed = dir.strip_suffix('/').unwrap_or(dir);
    trimmed
        .rfind('/')
        .map_or_else(String::new, |cut| format!("{}/", &trimmed[..cut]))
}

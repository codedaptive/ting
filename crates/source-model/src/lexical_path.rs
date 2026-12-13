use crate::normalize_path;

/// `path` with `/` separators and `.`, `..` and empty parts resolved; `None` when a `..` leaves the start.
pub fn lexical_path(path: &str) -> Option<String> {
    let path = normalize_path(path);
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

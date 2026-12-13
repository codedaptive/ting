//! `dir_segments`: the directory segments of a path.

/// The directory segments of `file_path` (`/` or `\` separated), without the file name.
pub(crate) fn dir_segments(file_path: &str) -> Vec<&str> {
    let mut segments: Vec<&str> = file_path
        .split(['/', '\\'])
        .filter(|s| !s.is_empty())
        .collect();
    segments.pop();
    segments
}

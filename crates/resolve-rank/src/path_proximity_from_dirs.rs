//! `path_proximity_from_dirs`: directory proximity of a pre-split path to a second file.

/// A score for how close `file_path` is to a path whose directory segments are `dirs`: 15 points per shared leading
/// directory, capped at 80. Callers that score many candidates against one path split it once.
pub(crate) fn path_proximity_from_dirs(dirs: &[&str], file_path: &str) -> usize {
    let mut other: Vec<&str> = file_path.split('/').collect();
    other.pop();
    let shared = dirs
        .iter()
        .zip(other.iter())
        .take_while(|(a, b)| a == b)
        .count();
    (shared * 15).min(80)
}

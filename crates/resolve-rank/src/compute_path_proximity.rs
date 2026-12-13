//! `compute_path_proximity`: directory proximity between two file paths.

use crate::dir_segments::dir_segments;
use crate::path_proximity_from_dirs::path_proximity_from_dirs;

/// Directory proximity of two file paths: 15 points per shared leading directory, capped at 80.
pub fn compute_path_proximity(a: &str, b: &str) -> usize {
    path_proximity_from_dirs(&dir_segments(a), b)
}

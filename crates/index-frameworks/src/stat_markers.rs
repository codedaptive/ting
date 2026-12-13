//! `stat_markers`: the modification time and size of each framework marker path.

use std::path::Path;
use std::time::SystemTime;

/// Each of `paths` (root-relative) with the modification time and size `std::fs::metadata` gives for it under `root`,
/// in the order given; `None` when the path is absent or its metadata cannot be read. Two equal answers for the same
/// paths mean none of them changed in between, as far as a stat can tell.
pub fn stat_markers(root: &Path, paths: &[String]) -> Vec<(String, Option<(SystemTime, u64)>)> {
    paths
        .iter()
        .map(|path| {
            let stat = std::fs::metadata(root.join(path))
                .ok()
                .and_then(|meta| Some((meta.modified().ok()?, meta.len())));
            (path.clone(), stat)
        })
        .collect()
}

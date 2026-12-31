use std::path::Path;

pub(crate) fn scanned_bytes(root: &Path, paths: &[String]) -> u64 {
    paths.iter().fold(0, |total, path| {
        total.saturating_add(std::fs::metadata(root.join(path)).map_or(0, |m| m.len()))
    })
}

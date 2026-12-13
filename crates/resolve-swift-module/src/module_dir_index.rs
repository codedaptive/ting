//! `module_dir_index`: where a SwiftPM module directory stands in a path.

/// The index in `dirs` of a SwiftPM module directory: the segment after the last `Sources` or `Tests`, or `None` when no
/// directory follows that segment (or there is none).
pub(crate) fn module_dir_index(dirs: &[&str]) -> Option<usize> {
    let at = dirs
        .iter()
        .rposition(|d| *d == "Sources" || *d == "Tests")?;
    (at + 1 < dirs.len()).then_some(at + 1)
}

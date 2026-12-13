//! `NotIndexedCounts`: the files and paths not in the index, split as rule 46 splits them.

/// Files and paths not in the index (SPEC-ting-server rule 46): `code`, the source files the `not-indexed`
/// reason counts, and `data`, the data files and ignored paths given only as the JSON's informational `dataFiles`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NotIndexedCounts {
    pub code: usize,
    pub data: usize,
}

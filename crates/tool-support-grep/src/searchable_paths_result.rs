/// Port of grep-core.ts `searchablePaths`'s return value: admitted paths and refused-file count.
pub(crate) struct SearchablePathsResult {
    pub paths: Vec<String>,
    pub skipped: usize,
}

//! `IndexState`: how the last full index run ended.

/// The fork's `getIndexState` values (`4fdda779`, `src/index.ts`:2175-2189). `Complete` is the only good state.
/// `Indexing` read back after the fact means a run was killed mid-index and the index is truncated; `Partial` means
/// the run finished but dropped files; `Failed` means it reported failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexState {
    /// A run started and has not finished.
    Indexing,
    /// The last run indexed every file it found.
    Complete,
    /// The last run finished but dropped files.
    Partial,
    /// The last run reported failure.
    Failed,
}

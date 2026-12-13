//! `RebuildInProgress`: what kind of index build another process is running in a request's data folder.

/// The kind of build `rebuild_in_progress_in` finds holding `rebuild.pid`, told apart by whether the folder's index
/// has a finished job yet (`Store::write_count`, spec rule 52).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebuildInProgress {
    /// The root's first build (spec rule 39): no job has finished on the folder's index, so no finished index
    /// exists yet and a command answers with the building note.
    FirstBuild,
    /// A rebuild over an index that has a finished job, or whose finished jobs cannot be read: a command answers from
    /// that index, with the CLI's partial-rebuild warning.
    OverFinishedIndex,
}

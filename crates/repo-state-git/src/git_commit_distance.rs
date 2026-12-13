//! `GitCommitDistance`: commit distance from the repository's history.

use std::path::PathBuf;

use crate::Vcs;

/// The fork's `commitDistance` as a `CommitDistance`: `Vcs::revision_distance` (the symmetric difference) asked in
/// `dir`'s repository.
pub struct GitCommitDistance<'a> {
    pub vcs: &'a dyn Vcs,
    /// A folder in the repository both commits belong to.
    pub dir: PathBuf,
}

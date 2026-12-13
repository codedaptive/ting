//! `GitCommitDistance`'s `CommitDistance` impl.

use super::{CommitDistance, GitCommitDistance};
use ::shared::git::nearest_existing_directory;
use crate::Revision;

impl CommitDistance for GitCommitDistance<'_> {
    /// Asks `Vcs::revision_distance` in `dir`'s nearest existing folder; any error is no distance. Which revisions
    /// may reach the version-control system is `Vcs::revision_distance`'s rule (`GitVcs` takes revision ids only).
    fn distance(&self, a: &str, b: &str) -> Option<u64> {
        let cwd = nearest_existing_directory(&self.dir)?;
        self.vcs.revision_distance(&cwd, &Revision(a.to_string()), &Revision(b.to_string())).ok()
    }
}

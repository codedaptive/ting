//! `OverlayError`: why an overlay build or a fold-in stopped.

use ::repo_state::VcsError;
use ::store::StoreError;

/// What ended `build_overlay`, `finish_overlay`, `catch_up_overlay` or `fold_in` before it finished.
#[derive(Debug)]
pub enum OverlayError {
    /// A store read or write failed.
    Store(StoreError),
    /// Version control could not answer the revision, the paths changed between two revisions, or the dirty paths.
    Vcs(VcsError),
    /// The base records neither a commit nor a fold under way (or records one it cannot read back), so there is no
    /// set of paths to fold; the caller runs a whole-tree sync instead.
    NoRevision,
    /// The base claims no revision, or a fold or an unfinished job is under way, so there is nothing to build a layer against yet
    /// (`catch_up_overlay`); the layer catches up once the base records a revision.
    BaseMoving,
}

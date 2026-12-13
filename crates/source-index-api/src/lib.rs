//! Changes on disk since the last source index.
mod pending_change_counts;
pub use pending_change_counts::PendingChangeCounts;
use std::path::Path;

/// Compare a source tree with a particular index using the reader's scan settings.
pub trait IndexChanges {
    type Error;
    /// Count inline, preserving any error from the open index.
    fn count(&self, root: &Path) -> Result<PendingChangeCounts, Self::Error>;
    /// Return no count if the bounded scan cannot finish. Propagate read failures.
    fn measure(&self, root: &Path) -> Result<Option<PendingChangeCounts>, Self::Error>;
}

//! Open the sidecar reader on demand.
use crate::IndexedProject;
use search::search::corpus::SearchReader;
use std::sync::{MutexGuard, PoisonError};

impl IndexedProject {
    /// The search sidecar's reader, held for the caller's search (a `SearchReader` answers one call at a time): the
    /// sidecar of `search_path`, the project's own index, or the bottom index's on an overlay, which has none.
    /// While there is none, this tries to open one first, which costs a file check while there is no file:
    /// `Ok` holding `None` is no sidecar (search by LIKE and fuzzy only, as the fork with FTS5 unavailable), and an
    /// error is a sidecar that is there but cannot be read, which the caller reports or searches without.
    pub fn sidecar(&self) -> Result<MutexGuard<'_, Option<SearchReader>>, String> {
        let mut slot = self.search.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = SearchReader::open(&self.search_path)?;
        }
        Ok(slot)
    }
}

//! `StoreLookupHost::take_search_error`.

use super::store_lookup_host::StoreLookupHost;

impl StoreLookupHost {
    /// The first search error kept since the last call, if any, and forget it: a sidecar that failed to open (that
    /// search went on without it) or a `search_nodes` error (that search answered no hits). See `StoreLookupHost`.
    pub fn take_search_error(&self) -> Option<String> {
        match self.search_error.lock() {
            Ok(mut slot) => slot.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        }
    }
}

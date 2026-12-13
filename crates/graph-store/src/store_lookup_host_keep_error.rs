//! `StoreLookupHost::keep_error`.

use super::store_lookup_host::StoreLookupHost;

impl StoreLookupHost {
    /// Keep `err` for `take_search_error` unless an earlier one is kept. A poisoned lock is still used: the slot
    /// holds only an error.
    pub(super) fn keep_error(&self, err: String) {
        let mut slot = match self.search_error.lock() {
            Ok(slot) => slot,
            Err(poisoned) => poisoned.into_inner(),
        };
        slot.get_or_insert(err);
    }
}

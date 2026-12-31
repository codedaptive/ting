//! The builder's hold-index writer open and its test-only timeout record.

#[cfg(test)]
use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

use ::store::Store;
use ::store::StoreError;

#[cfg(test)]
thread_local! {
    static OPENED_WITH: RefCell<Vec<Duration>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn open_index_writer(path: &Path, busy_timeout: Duration) -> Result<Store, StoreError> {
    Store::open_writer_with_busy_timeout(path, handed_to_store(busy_timeout))
}

/// Returns `busy_timeout` unchanged; in tests it also records it for `take_opened_with`.
fn handed_to_store(busy_timeout: Duration) -> Duration {
    #[cfg(test)]
    OPENED_WITH.with(|opened| opened.borrow_mut().push(busy_timeout));
    busy_timeout
}

/// Takes this thread's recorded store-open timeouts, clearing them for the next observation.
#[cfg(test)]
pub(super) fn take_opened_with() -> Vec<Duration> {
    OPENED_WITH.with(|opened| std::mem::take(&mut *opened.borrow_mut()))
}

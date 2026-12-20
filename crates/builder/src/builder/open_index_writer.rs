//! The builder's hold-index writer open and its test-only timeout record.

use std::path::Path;
use std::time::Duration;

use ::store::Store;
use ::store::StoreError;

pub(super) fn open_index_writer(path: &Path, busy_timeout: Duration) -> Result<Store, StoreError> {
    Store::open_writer_with_busy_timeout(path, handed_to_store(busy_timeout))
}

fn handed_to_store(busy_timeout: Duration) -> Duration {
    busy_timeout
}

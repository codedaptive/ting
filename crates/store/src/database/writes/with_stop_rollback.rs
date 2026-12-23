use std::cell::Cell;

use persistence_kit::StorageError;

use crate::database::base::store_error::StoreError;
use crate::database::writes::StopOutcome;

pub(in crate::database) fn with_stop_rollback<T: Default>(
    write: impl FnOnce(&dyn Fn() -> StoreError) -> Result<T, StoreError>,
) -> Result<StopOutcome<T>, StoreError> {
    let stopped = Cell::new(false);
    let rollback = || {
        stopped.set(true);
        StoreError::Kit(StorageError::BackendError { underlying: "write stopped".into() })
    };
    match write(&rollback) {
        Ok(value) => Ok(StopOutcome { value, stopped: false }),
        Err(_) if stopped.get() => Ok(StopOutcome { value: T::default(), stopped: true }),
        Err(error) => Err(error),
    }
}

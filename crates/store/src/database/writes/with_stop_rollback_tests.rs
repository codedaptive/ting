use super::with_stop_rollback::with_stop_rollback;
use crate::database::base::store_error::StoreError;
use crate::database::writes::StopOutcome;

#[test]
fn with_stop_rollback_maps_only_the_stop_error_to_stopped() {
    let done = with_stop_rollback(|_| Ok(7_usize)).unwrap();
    assert_eq!(done, StopOutcome { value: 7, stopped: false });

    let stopped = with_stop_rollback(|rollback| -> Result<usize, StoreError> { Err(rollback()) }).unwrap();
    assert_eq!(stopped, StopOutcome { value: 0, stopped: true });

    let failed = with_stop_rollback(|_| -> Result<usize, StoreError> { Err(StoreError::ReadOnly) });
    assert!(matches!(failed, Err(StoreError::ReadOnly)));
}

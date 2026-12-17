// codechi:test rit
use super::measurement_pending::MeasurementPending;
use ::store::StoreError;
use std::path::Path;

#[test]
fn settlement_is_first_wins_and_error_copies_keep_the_pinned_path_and_display() {
    let pending = MeasurementPending::new(Path::new("pinned/index.db").to_path_buf());
    pending.settle(Err(StoreError::ReadOnly));
    pending.settle(Ok(None));
    assert!(pending.stop.requested());
    assert!(matches!(pending.answer(), Err(StoreError::ReadOnly)));
    assert!(
        matches!(pending.answer(), Err(StoreError::Unreadable { path, reason })
        if path == Path::new("pinned/index.db") && reason == StoreError::ReadOnly.to_string())
    );
}

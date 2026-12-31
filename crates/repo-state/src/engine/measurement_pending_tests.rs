// codechi:test rit
use super::measurement_pending::MeasurementPending;
use super::{PendingChangeCounts, PendingChangeReport};
use ::store::StoreError;
use std::path::Path;
use std::sync::mpsc::{self, TrySendError};

#[test]
fn measurement_pending_keeps_sparse_unread_after_a_later_settle() {
    let pending = MeasurementPending::new("index.db".into());
    pending.settle(Ok(Some(PendingChangeReport {
        counts: PendingChangeCounts::default(),
        sparse_unread: true,
    })));
    pending.settle(Ok(None));
    assert!(matches!(
        pending.settled_answer(),
        Some(Ok(Some(PendingChangeReport { sparse_unread: true, .. })))
    ));
}

#[test]
fn settlement_is_first_wins_drops_the_receiver_and_error_copies_keep_the_pinned_path_and_display() {
    let pending = MeasurementPending::new(Path::new("pinned/index.db").to_path_buf());
    let (send, receive) = mpsc::sync_channel(0);
    *pending.receive.lock().unwrap() = Some(receive);
    pending.settle(Err(StoreError::ReadOnly));
    pending.settle(Ok(None));
    assert!(pending.stop.requested());
    assert!(
        matches!(send.try_send(Ok(None)), Err(TrySendError::Disconnected(_))),
        "a worker sending after settlement is not left blocked"
    );
    assert!(matches!(
        pending.settled_answer(),
        Some(Err(StoreError::ReadOnly))
    ));
    assert!(
        matches!(pending.settled_answer(), Some(Err(StoreError::Unreadable { path, reason }))
        if path == Path::new("pinned/index.db") && reason == StoreError::ReadOnly.to_string())
    );
}

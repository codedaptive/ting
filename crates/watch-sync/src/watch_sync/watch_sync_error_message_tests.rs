// codechi:test zut
use super::WatchSyncError;

// The distinct not-held error preserves its message.
#[test]
fn s139_not_held_gives_its_message() {
    assert_eq!(WatchSyncError::NotHeld("/x/r is not held by the index builder".into()).message(), "/x/r is not held by the index builder");
}

#[test]
fn either_mode_gives_its_message() {
    assert_eq!(WatchSyncError::LockUnavailable("held".into()).message(), "held");
    assert_eq!(WatchSyncError::Failed("boom".into()).message(), "boom");
}

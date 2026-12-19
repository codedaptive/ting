// codechi:test zut
use super::cancelled_by_overlay::cancelled_by_overlay;
use ::watch_sync::WatchSyncError;

#[test]
fn says_the_build_was_cancelled_and_the_layer_is_built() {
    let WatchSyncError::NotHeld(message) = cancelled_by_overlay("/repo/wt") else { panic!("not NotHeld") };
    assert!(message.contains("/repo/wt"), "{message}");
    assert!(message.contains("cancelled"), "{message}");
    assert!(message.contains("layer"), "{message}");
    assert!(!message.contains("replaced"), "{message}");
}

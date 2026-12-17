// codechi:test zut
use super::DaemonStartError;

#[test]
fn a_held_lock_differs_from_a_failure() {
    assert_ne!(
        DaemonStartError::LockHeld {
            existing: None,
            contents: None
        },
        DaemonStartError::Failed(String::new())
    );
}

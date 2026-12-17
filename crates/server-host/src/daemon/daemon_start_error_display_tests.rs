// codechi:test zut
use super::server_lock_tests::sample;
use super::DaemonStartError;

#[test]
fn says_who_holds_the_lock_or_what_failed() {
    let held = DaemonStartError::LockHeld {
        existing: Some(sample()),
        contents: None,
    };
    assert_eq!(
        held.to_string(),
        format!(
            "Another server (pid {}) already holds the lock",
            sample().pid
        )
    );
    let unknown = DaemonStartError::LockHeld {
        existing: None,
        contents: Some("{".into()),
    };
    assert_eq!(
        unknown.to_string(),
        "Another server (pid unknown) already holds the lock"
    );
    assert_eq!(
        DaemonStartError::Failed("no socket".into()).to_string(),
        "no socket"
    );
}

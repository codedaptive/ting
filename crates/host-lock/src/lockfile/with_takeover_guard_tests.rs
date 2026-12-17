// codechi:test rit
use super::with_takeover_guard;
use ::shared::test_pids::dead_pid;
use ::shared::test_repo::TempDir;
use std::time::{Duration, SystemTime};

#[test]
fn runs_inside_the_guard_and_removes_it_after() {
    let tmp = TempDir::new("guard");
    let lock = tmp.join("server.pid");
    let guard = tmp.join("server.pid.takeover");
    let seen = with_takeover_guard(&lock, || {
        let body = std::fs::read_to_string(&guard).unwrap();
        // A nested takeover of the same lock by this process is busy, not a stale guard of its own pid.
        let nested = with_takeover_guard(&lock, || ());
        (body, nested)
    });
    assert_eq!(seen, Some((std::process::id().to_string(), None)));
    assert!(!guard.exists());
}

#[test]
fn a_guard_left_by_a_dead_taker_is_cleared() {
    let tmp = TempDir::new("guard-dead");
    let lock = tmp.join("server.pid");
    std::fs::write(tmp.join("server.pid.takeover"), dead_pid().to_string()).unwrap();
    assert_eq!(with_takeover_guard(&lock, || 7), Some(7));
}

#[test]
fn a_young_guard_of_a_live_taker_is_busy_and_an_old_one_is_cleared() {
    let tmp = TempDir::new("guard-live");
    let lock = tmp.join("server.pid");
    let guard = tmp.join("server.pid.takeover");
    // Pid 1 is always alive (signal 0 to it is refused, which still means alive).
    std::fs::write(&guard, "1").unwrap();
    assert_eq!(with_takeover_guard(&lock, || ()), None);
    assert!(guard.exists());
    let file = std::fs::File::options().write(true).open(&guard).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(60))
        .unwrap();
    drop(file);
    assert_eq!(with_takeover_guard(&lock, || ()), Some(()));
    assert!(!guard.exists());
}

#[test]
fn a_young_empty_guard_is_held_as_a_taker_mid_write() {
    let tmp = TempDir::new("guard-empty");
    let lock = tmp.join("server.pid");
    std::fs::write(tmp.join("server.pid.takeover"), "").unwrap();
    assert_eq!(with_takeover_guard(&lock, || ()), None);
}

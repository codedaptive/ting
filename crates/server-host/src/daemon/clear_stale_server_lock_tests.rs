// codechi:test rit
use super::server_lock_tests::sample;
use super::{clear_stale_server_lock, ServerLock};
use ::shared::test_pids::dead_pid;
use ::shared::test_repo::TempDir;

fn lock_of(pid: u32) -> ServerLock {
    ServerLock { pid, ..sample() }
}

#[test]
fn clears_a_dead_holders_lock_only_while_it_holds_the_judged_text() {
    let tmp = TempDir::new("clear-stale");
    let pid_file = tmp.join("server.pid");
    let dead = lock_of(dead_pid()).encode();
    std::fs::write(&pid_file, &dead).unwrap();
    assert!(!clear_stale_server_lock(&pid_file, "other text", false));
    assert!(pid_file.exists());
    assert!(clear_stale_server_lock(&pid_file, &dead, false));
    assert!(!pid_file.exists());
    // Already gone counts as cleared.
    assert!(clear_stale_server_lock(&pid_file, &dead, false));
}

#[test]
fn a_live_holder_is_kept_unless_its_identity_was_disproved() {
    let tmp = TempDir::new("clear-live");
    let pid_file = tmp.join("server.pid");
    let live = lock_of(std::process::id()).encode();
    std::fs::write(&pid_file, &live).unwrap();
    assert!(!clear_stale_server_lock(&pid_file, &live, false));
    assert!(pid_file.exists());
    assert!(clear_stale_server_lock(&pid_file, &live, true));
    assert!(!pid_file.exists());
}

#[test]
fn an_unreadable_record_is_stale() {
    let tmp = TempDir::new("clear-malformed");
    let pid_file = tmp.join("server.pid");
    std::fs::write(&pid_file, "{").unwrap();
    assert!(clear_stale_server_lock(&pid_file, "{", false));
}

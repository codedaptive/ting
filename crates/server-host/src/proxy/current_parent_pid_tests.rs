// codechi:test rit
use super::current_parent_pid;
use ::host_lock::lockfile::is_process_alive;

#[test]
fn names_a_live_process_other_than_this_one() {
    let parent = current_parent_pid();
    assert_ne!(parent, std::process::id());
    assert!(is_process_alive(parent));
}

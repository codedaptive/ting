// codechi:test zut
use super::own_lock_verdict::own_lock_verdict;

#[test]
fn a_lock_this_process_already_held_is_never_the_seeds() {
    assert!(!own_lock_verdict(Some(7), 7, true));
    assert!(!own_lock_verdict(Some(7), 7, false));
}

#[test]
fn otherwise_the_try_decides() {
    assert!(own_lock_verdict(None, 7, true));
    assert!(!own_lock_verdict(None, 7, false));
    assert!(own_lock_verdict(Some(23), 7, true));
    assert!(!own_lock_verdict(Some(23), 7, false));
}

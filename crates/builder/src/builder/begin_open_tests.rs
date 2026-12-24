// codechi:test zit
use super::begin_open::begin_open;
use super::builder_test_support::{default_key, idle_shared};
use super::hold::Hold;

#[test]
fn starting_an_overlay_open_keeps_owed_work_and_the_recorded_failure() {
    let (shared, _) = idle_shared("begin-overlay-open");
    let key = default_key("/r");
    {
        let mut state = shared.lock();
        state.holds.insert(key.clone(), Hold::opening(1));
        state.layer_builds_owed.insert(key.clone());
        state.layer_failures.insert(key.clone(), "old failure".into());
    }
    assert_eq!(begin_open(&shared, &key, true), Some(1));
    let state = shared.lock();
    assert!(state.layer_builds_owed.contains(&key));
    assert_eq!(state.layer_failures[&key], "old failure");
}

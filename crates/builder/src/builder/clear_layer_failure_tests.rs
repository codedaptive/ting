// codechi:test zit
use super::builder_test_support::{default_key, idle_shared};
use super::clear_layer_failure::clear_layer_failure;

#[test]
fn clearing_a_layer_failure_removes_only_that_keys_failure() {
    let (shared, _) = idle_shared("clear-layer-failure");
    {
        let mut state = shared.lock();
        state.layer_failures.insert(default_key("/r"), "stopped".into());
        state.layer_failures.insert(default_key("/other"), "kept".into());
    }
    clear_layer_failure(&shared, &default_key("/r"));
    let state = shared.lock();
    assert_eq!(state.layer_failures.get(&default_key("/r")), None);
    assert_eq!(state.layer_failures.get(&default_key("/other")).map(String::as_str), Some("kept"));
}

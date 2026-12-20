// codechi:test zit
use std::sync::Arc;

use super::builder_client_test_support::script;
use super::client_shared::ClientShared;
use super::spawn_builder::spawn_builder;

#[test]
fn a_stopping_client_starts_nothing() {
    let (options, _) = script("");
    let shared = Arc::new(ClientShared::new(options));
    let mut state = shared.lock();
    state.stopping = true;
    spawn_builder(&shared, &mut state);
    assert!(state.child.is_none() && state.restart_at.is_none());
}

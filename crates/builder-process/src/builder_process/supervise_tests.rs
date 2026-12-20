// codechi:test rit
use std::sync::Arc;
use std::time::Instant;

use super::builder_client_test_support::{script, ANSWERING};
use super::client_shared::ClientShared;
use super::supervise::supervise;

#[test]
fn a_stopping_client_starts_nothing_and_returns() {
    let shared = Arc::new(ClientShared::new(script(ANSWERING).0));
    {
        let mut state = shared.lock();
        state.restart_at = Some(Instant::now());
        state.stopping = true;
    }
    supervise(shared.clone());
    assert!(shared.lock().child.is_none());
}

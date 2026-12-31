// codechi:test zit
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::{PinnedOpener, PinnedOpenerDeps};

// The shared fake also builds indexed roots, which these tests do not need.
#[allow(dead_code)]
#[path = "fake_deps_tests.rs"]
mod fake;
use fake::FakeDeps;

#[test]
fn zut_a_new_opener_is_not_stopped_runs_no_pass_and_has_nothing_logged() {
    let opener = PinnedOpener::new(Arc::new(FakeDeps::new(vec![])));
    assert!(!opener.stopped.load(Ordering::SeqCst));
    let flight = opener.flight.lock().unwrap();
    assert!(!flight.running);
    assert_eq!(flight.generation, 0);
    assert_eq!(flight.waiting, 0);
    assert!(opener.last_logged.lock().unwrap().is_empty());
    assert!(opener.failed.lock().unwrap().is_empty());
}

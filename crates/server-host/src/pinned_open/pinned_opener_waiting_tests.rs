// codechi:test zit
use std::sync::Arc;

use super::{PinnedOpener, PinnedOpenerDeps};

// The shared fake also builds indexed roots, which these tests do not need.
#[allow(dead_code)]
#[path = "fake_deps_tests.rs"]
mod fake;
use fake::FakeDeps;

#[test]
fn zut_waiting_is_zero_with_no_pass_running() {
    let opener = PinnedOpener::new(Arc::new(FakeDeps::new(vec![])));
    assert_eq!(opener.waiting(), 0);
    opener.pass();
    assert_eq!(opener.waiting(), 0);
}

#[test]
fn zut_waiting_reports_the_callers_counted_on_the_flight() {
    let opener = PinnedOpener::new(Arc::new(FakeDeps::new(vec![])));
    opener.flight.lock().unwrap().waiting = 2;
    assert_eq!(opener.waiting(), 2);
}

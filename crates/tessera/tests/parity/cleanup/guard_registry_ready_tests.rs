// codechi:test rit
//! guard_registry_ready's 20 s hang guard must fail closed and visibly: a void caller against a root held busy panics
//! naming that root, and leaves its entry untouched.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;

use crate::test_dir::TestDir;

use super::{guard_hang_guard_set, guard_registry};

#[test]
fn hang_guard_set_panics_naming_the_busy_root_when_the_wait_expires() {
    // slow: waits out guard_registry_ready's 20 s hang guard against a root held busy
    let dir = TestDir::new("guard-ready-busy");
    let root = dir.path.clone();
    let created = {
        let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        let created = !fixtures.contains_key(&root);
        fixtures.entry(root.clone()).or_default().in_teardown = true;
        created
    };

    let outcome = catch_unwind(AssertUnwindSafe(|| {
        guard_hang_guard_set(&root, Duration::from_secs(1))
    }));

    let hang_guard = {
        let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
        let fixture = fixtures.get_mut(&root).map(|fixture| {
            fixture.in_teardown = false;
            fixture.hang_guard
        });
        if created {
            fixtures.remove(&root);
        }
        fixture.flatten()
    };

    let payload = match outcome {
        Ok(()) => panic!(
            "guard_hang_guard_set returned silently after the hang guard expired on busy root {}",
            root.display()
        ),
        Err(payload) => payload,
    };
    let message = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or_default();
    let shown = root.display().to_string();
    assert!(
        message.contains(&shown),
        "panic {message:?} does not name the root {shown}"
    );
    assert!(
        message.contains("busy"),
        "panic {message:?} does not say the root is busy"
    );
    assert_eq!(
        hang_guard, None,
        "the expired wait set hang_guard on {shown}"
    );
}

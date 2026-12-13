//! Restore OS observation without replacing ownership; wait at most 20 s for teardown or collection, then panic on expiry.
use std::path::Path;

use super::guard_registry_ready;

pub fn guard_probe_restore(root: &Path) {
    let mut fixtures = match guard_registry_ready(root) {
        Ok(fixtures) => fixtures,
        Err(diagnostic) => panic!("{diagnostic}"),
    };
    if let Some(fixture) = fixtures.get_mut(root) {
        fixture.probe_errno = None;
    }
}

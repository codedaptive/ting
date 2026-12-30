//! Override only the fixture's 60 s kernel-exit guard; wait at most 20 s for teardown or collection, then panic on expiry.
use std::path::Path;
use std::time::Duration;

use super::guard_registry_ready;

pub fn guard_hang_guard_set(root: &Path, guard: Duration) {
    let mut fixtures = match guard_registry_ready(root) {
        Ok(fixtures) => fixtures,
        Err(diagnostic) => panic!("{diagnostic}"),
    };
    fixtures.entry(root.to_path_buf()).or_default().hang_guard = Some(guard);
}

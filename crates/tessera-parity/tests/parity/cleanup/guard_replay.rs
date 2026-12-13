//! Controlled signal/identity inputs to the shared fixture boundary, not a separate teardown algorithm.
use std::path::Path;

use super::{guard_registry_ready, guard_teardown, GuardReport, GuardSignal};

pub fn guard_replay(root: &Path, signal: GuardSignal, unowned: &[u32]) -> GuardReport {
    {
        // Wait up to 20 s for teardown or collection; expiry reports the busy root without changing its inputs.
        let mut fixtures = match guard_registry_ready(root) {
            Ok(fixtures) => fixtures,
            Err(diagnostic) => {
                return GuardReport {
                    events: Vec::new(),
                    diagnostic: Some(diagnostic),
                };
            }
        };
        let fixture = fixtures.entry(root.to_path_buf()).or_default();
        fixture.signal = signal;
        fixture.unowned = unowned.to_vec();
    }
    guard_teardown(root, true)
}

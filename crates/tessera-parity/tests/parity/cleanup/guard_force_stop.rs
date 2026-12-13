//! Release only a regression's retained fixture using its original Child handles after recording its evidence.
//! Wait at most 20 s for an owner tearing down or collecting; expiry panics without changing its handles.
use std::path::Path;

use super::{guard_registry_ready, guard_teardown, GuardSignal};

pub fn guard_force_stop(root: &Path) {
    {
        let mut fixtures = match guard_registry_ready(root) {
            Ok(fixtures) => fixtures,
            Err(diagnostic) => panic!("{diagnostic}"),
        };
        let fixture = fixtures.entry(root.to_path_buf()).or_default();
        fixture.signal = GuardSignal::Kill;
        fixture.unowned.clear();
        for process in &mut fixture.processes {
            process.expected = process.child.id();
        }
    }
    let report = guard_teardown(root, true);
    assert!(report.diagnostic.is_none(), "{report:?}");
}

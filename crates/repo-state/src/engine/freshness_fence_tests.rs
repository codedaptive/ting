// codechi:test zit
use std::path::Path;

use super::measurement_registry::MeasurementRegistry;

#[test]
fn dropping_a_fence_lifts_one_fence_of_its_own_database() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let fences_of = |name: &str| {
        let state = REGISTRY.state.lock().unwrap();
        state.fenced.iter().filter(|path| path.ends_with(name)).count()
    };
    let first = REGISTRY.fence(Path::new("first.db"));
    let again = REGISTRY.fence(Path::new("first.db"));
    let second = REGISTRY.fence(Path::new("second.db"));
    drop(again);
    assert_eq!((fences_of("first.db"), fences_of("second.db")), (1, 1));
    drop(first);
    assert_eq!((fences_of("first.db"), fences_of("second.db")), (0, 1));
    drop(second);
    assert_eq!((fences_of("first.db"), fences_of("second.db")), (0, 0));
}

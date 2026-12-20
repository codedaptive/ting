// codechi:test zit
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;

#[test]
fn a_zero_budget_without_a_pending_root_never_admits_work() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let samples = AtomicUsize::new(0);
    let clock = || {
        samples.fetch_add(1, Ordering::SeqCst);
        Instant::now()
    };
    let answer = bounded_measurement(
        &REGISTRY,
        Path::new("before-work"),
        Path::new("pinned.db"),
        Duration::ZERO,
        &clock,
        |_, _| panic!("zero budget must not invoke work"),
    );
    assert_eq!(answer.unwrap(), None);
    assert_eq!(samples.load(Ordering::SeqCst), 1);
    assert!(REGISTRY.is_idle());
}

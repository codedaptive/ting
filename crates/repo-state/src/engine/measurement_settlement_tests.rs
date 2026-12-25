// codechi:test zit
use super::measurement_pending::MeasurementPending;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_settlement::measurement_settlement;
use std::path::Path;
use std::sync::Arc;

#[test]
fn a_late_old_settlement_does_not_remove_a_new_pending_entry_for_the_same_root() {
    let registry = MeasurementRegistry::new();
    let old = Arc::new(MeasurementPending::new(Path::new("old.db").to_path_buf()));
    let new = Arc::new(MeasurementPending::new(Path::new("new.db").to_path_buf()));
    registry
        .state
        .lock()
        .unwrap()
        .pending
        .push((Path::new("root").to_path_buf(), new.clone()));
    measurement_settlement(&registry, &old, Ok(None));
    let state = registry.state.lock().unwrap();
    assert_eq!(state.pending.len(), 1);
    assert!(Arc::ptr_eq(&state.pending[0].1, &new));
    assert_eq!(old.settled_answer().map(Result::unwrap), Some(None));
}

// codechi:test zut
use super::measurement_pending::MeasurementPending;
use super::measurement_registry::MeasurementRegistry;
use super::settle_registered::settle_registered;
use super::{PendingChangeCounts, PendingChangeReport};
use std::path::Path;
use std::sync::Arc;

#[test]
fn settling_removes_only_its_own_key_and_settles_its_answer() {
    let registry = MeasurementRegistry::new();
    let settled = Arc::new(MeasurementPending::new(Path::new("a.db").to_path_buf()));
    let other = Arc::new(MeasurementPending::new(Path::new("b.db").to_path_buf()));
    let counts = PendingChangeReport {
        counts: PendingChangeCounts { added: 3, ..Default::default() },
        sparse_unread: false,
    };
    let mut state = registry.state.lock().unwrap();
    state.pending.push((Path::new("a").to_path_buf(), settled.clone()));
    state.pending.push((Path::new("b").to_path_buf(), other.clone()));
    settle_registered(&mut state, &settled, Ok(Some(counts)));
    assert_eq!(state.pending.len(), 1);
    assert!(Arc::ptr_eq(&state.pending[0].1, &other));
    assert_eq!(
        settled.settled_answer().map(Result::unwrap),
        Some(Some(counts))
    );
    assert!(other.settled_answer().is_none());
}

use super::{open_fake_project, OpenProjects};
use ::store::registry::RegistryState;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

#[test]
fn status_registry_state_reads_once_per_request_without_caching() {
    let projects = OpenProjects::new(open_fake_project(), None);
    assert!(projects.status_registry_state().is_none());
    let sequence = AtomicI64::new(1);
    let projects = projects.with_status_registry(Arc::new(move || Some(RegistryState {
        graphs: vec![], branches: vec![], own_layers: vec![], jobs: vec![], leases: vec![],
        rebuilt_at: Some(sequence.fetch_add(1, Ordering::SeqCst)),
    })));
    let first = projects.status_registry_state().unwrap();
    let second = projects.status_registry_state().unwrap();
    assert_eq!((first.rebuilt_at, second.rebuilt_at), (Some(1), Some(2)));
}

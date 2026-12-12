use super::builder_test_support::{default_key, indexed_repo, service};
use super::ensure_open_root::ensure_open_root;
use super::EnsureOutcome;

#[test]
fn an_open_ensure_marks_the_ready_index_hold() {
    let root = indexed_repo("ensure-open-root");
    let (service, _) = service("ensure-open");
    let path = root.to_str().unwrap();
    assert_eq!(ensure_open_root(&service.shared, path, None), EnsureOutcome::Ready { root: path.into() });
    assert!(service.shared.lock().holds[&default_key(path)].open);
}

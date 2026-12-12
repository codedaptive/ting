use std::sync::Arc;
use std::time::Duration;

use super::builder_test_support::{default_key, idle_shared_with, indexed_repo, repo, service};
use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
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

mod integration {
    use super::*;

    #[test]
    fn an_open_ensure_during_a_build_marks_the_later_hold_open() {
        let root = repo("ensure-open-building");
        let (shared, _) = idle_shared_with("ensure-open-building", |options| {
            options.timing.open_wait = Duration::ZERO;
            options.env = Arc::new(|_| None);
        });
        let key = HoldKey::of(&root, None);
        shared.lock().building.insert(key.clone());
        assert_eq!(
            ensure_open_root(&shared, root.to_str().unwrap(), None),
            EnsureOutcome::Building { root: key.root.clone() }
        );
        shared.lock().building.remove(&key);
        assert_eq!(hold_root(&shared, &root, None), HoldResult::Opening);
        assert!(shared.lock().holds[&key].open);
    }
}

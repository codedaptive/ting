// codechi:test zit
use std::sync::Arc;
use std::time::Duration;

use super::builder_test_support::{default_key, idle_shared_with, indexed_repo, repo, service};
use super::hold_key::HoldKey;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::ensure_open_root::ensure_open_root;
use super::EnsureOutcome;

mod integration {
    use super::*;
    use super::super::builder_test_support::OtherProcess;
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use ::host_lock::writer::REBUILD_LOCK_FILE;

    #[test]
    fn an_open_ensure_marks_the_ready_index_hold() {
        let root = indexed_repo("ensure-open-root");
        let (service, _) = service("ensure-open");
        let path = root.to_str().unwrap();
        assert_eq!(ensure_open_root(&service.shared, path, None), EnsureOutcome::Ready { root: path.into() });
        assert!(service.shared.lock().holds[&default_key(path)].open);
    }

    #[test]
    fn an_open_ensure_during_a_build_marks_the_existing_hold_open() {
        let root = repo("ensure-open-existing-hold");
        let (shared, _) = idle_shared_with("ensure-open-existing-hold", |options| {
            options.timing.open_wait = Duration::ZERO;
            options.env = Arc::new(|_| None);
        });
        let key = HoldKey::of(&root, None);
        {
            let mut state = shared.lock();
            state.building.insert(key.clone());
            state.holds.insert(key.clone(), Hold { phase: HoldPhase::Held, ..Hold::opening(1) });
        }
        assert_eq!(ensure_open_root(&shared, root.to_str().unwrap(), None), EnsureOutcome::Building { root: key.root.clone() });
        let state = shared.lock();
        assert!(state.holds[&key].open);
        assert!(!state.open_intents.contains(&key));
    }

    #[test]
    fn an_open_ensure_during_another_process_build_stores_no_open_intent() {
        let root = repo("ensure-open-foreign-build");
        let other = OtherProcess::start();
        let (shared, _) = idle_shared_with("ensure-open-foreign-build", |options| {
            options.timing.open_wait = Duration::ZERO;
            options.env = Arc::new(|_| None);
        });
        other.holds(&root, REBUILD_LOCK_FILE);
        let key = HoldKey::of(&root, None);
        assert!(!shared.lock().building.contains(&key));
        assert_eq!(ensure_open_root(&shared, root.to_str().unwrap(), None), EnsureOutcome::Building { root: key.root.clone() });
        assert!(!shared.lock().open_intents.contains(&key));
    }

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

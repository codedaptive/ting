// codechi:test rit
use super::builder_test_support::{idle_shared_with, indexed_repo, service, OtherProcess};
use super::caught_up::caught_up;
use super::close_held_root::close_held_root;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use super::builder_test_support::default_key;

mod integration {
    use super::*;

    #[test]
    fn rit_close_keeps_both_locks_and_marks_the_key_building_without_queueing_an_open() {
        for (name, held) in [("close-held-root", true), ("close-unheld-root", false)] {
            let root = indexed_repo(name);
            let key = default_key(root.to_string_lossy());
            let running = held.then(|| service(name).0);
            let shared = if let Some(service) = &running {
                assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
                caught_up(&service.shared, &key.root, None);
                service.shared.clone()
            } else {
                idle_shared_with(name, |options| options.timing.open_wait = std::time::Duration::ZERO).0
            };
            assert_eq!(close_held_root(&shared, &root, None), Ok(()), "{name}");
            let state = shared.lock();
            assert!(state.building.contains(&key), "{name}");
            assert!(state.holds.is_empty(), "{name}");
            assert!(state.queue.state().waiting.iter().all(|job| job.kind != crate::JobKind::Open), "{name}");
            drop(state);
            let pid = Some(std::process::id());
            assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), pid, "{name}");
            assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).map(|w| w.pid), pid, "{name}");
        }
    }

    #[test]
    fn rit_a_root_another_process_writes_is_in_use_and_nothing_is_taken() {
        let other = OtherProcess::start();
        let root = indexed_repo("close-held-root-foreign-repo");
        other.holds(&root, WRITER_LOCK_FILE);
        let (service, _) = service("close-held-root-foreign");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(close_held_root(&service.shared, &root, None), Err(format!("the index of {key} is in use")));
        assert!(!service.shared.lock().building.contains(&default_key(&key)));
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(other.0.id()));
    }
}

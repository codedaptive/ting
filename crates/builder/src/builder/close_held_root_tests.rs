// codechi:test rit
use super::builder_test_support::{indexed_repo, service, OtherProcess};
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
    fn rit_a_held_root_closes_with_its_locks_kept_and_its_key_building() {
        let root = indexed_repo("close-held-root-repo");
        let (service, _) = service("close-held-root");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &key, None);
        assert_eq!(close_held_root(&service.shared, &root, None), Ok(()));
        let state = service.shared.lock();
        assert!(state.building.contains(&default_key(&key)));
        assert!(state.holds.is_empty());
        drop(state);
        let pid = Some(std::process::id());
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), pid);
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).map(|w| w.pid), pid);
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

// codechi:test rit
use super::builder_test_support::{repo, OtherProcess};
use super::lock_unavailable::lock_unavailable;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::watch_sync::WatchSyncError;

#[test]
fn rit_a_free_root_or_one_this_process_writes_is_available() {
    let root = repo("lock-free");
    assert_eq!(lock_unavailable(&root, None), None);
    let own = format!("{{\"pid\":{},\"mode\":\"builder\",\"startedAt\":1}}\n", std::process::id());
    let path = writer_pid_path(&root, WRITER_LOCK_FILE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, own).unwrap();
    assert_eq!(lock_unavailable(&root, None), None);
}

mod integration {
    use super::*;

    #[test]
    fn rit_another_live_writer_or_a_rebuild_is_contention() {
        let other = OtherProcess::start();
        let root = repo("lock-writer");
        other.holds(&root, WRITER_LOCK_FILE);
        let Some(WatchSyncError::LockUnavailable(message)) = lock_unavailable(&root, None) else {
            panic!("another writer's writer.pid is contention")
        };
        assert!(message.contains(&format!("PID {}", other.0.id())), "{message}");

        let rebuilding = repo("lock-rebuild");
        other.holds(&rebuilding, REBUILD_LOCK_FILE);
        let Some(WatchSyncError::LockUnavailable(message)) = lock_unavailable(&rebuilding, None) else {
            panic!("a rebuild is contention")
        };
        assert!(message.contains("rebuild.pid"), "{message}");
    }

    #[test]
    fn rit_a_dead_writers_lock_is_no_contention() {
        let root = repo("lock-dead");
        let mut other = OtherProcess::start();
        other.holds(&root, WRITER_LOCK_FILE);
        other.0.kill().unwrap();
        other.0.wait().unwrap();
        assert_eq!(lock_unavailable(&root, None), None);
    }
}

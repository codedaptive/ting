use super::read_server_lock;
use super::test_server::write_lock;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;

#[test]
fn reads_this_state_dirs_record_and_ignores_a_copied_or_broken_one() {
    let tmp = TempDir::new("read-lock");
    let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &tmp.path).unwrap();
    assert_eq!(read_server_lock(&paths), None);
    let lock = write_lock(&paths, 42, "1.0.0");
    assert_eq!(read_server_lock(&paths), Some(lock.clone()));
    let copied = crate::daemon::ServerLock {
        state_id: "9:9".into(),
        ..lock
    };
    std::fs::write(&paths.pid_file, copied.encode()).unwrap();
    assert_eq!(read_server_lock(&paths), None);
    std::fs::write(&paths.pid_file, "{").unwrap();
    assert_eq!(read_server_lock(&paths), None);
}

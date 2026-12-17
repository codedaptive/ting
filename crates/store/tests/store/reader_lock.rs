// codechi:test zit
//! Opening another reader must preserve a live reader's database-file lock.

#[cfg(unix)]
#[test]
fn opening_another_reader_preserves_the_live_readers_posix_lock() {
    use crate::temp_dir::TempDir;
    use rusqlite::{Connection, ErrorCode};
    use std::process::Command;
    use std::time::Duration;
    use ::store::Store;

    if let Some(path) = std::env::var_os("CCTING_READER_LOCK_CHILD") {
        let connection = Connection::open(path).unwrap();
        connection.busy_timeout(Duration::ZERO).unwrap();
        // Exclusive WAL mode needs the database-file lock, not just a shm writer lock.
        let acquire = connection.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE");
        if std::env::var_os("CCTING_READER_EXPECT_LOCKED").is_some() {
            let error = acquire.expect_err("the live reader must retain its database-file lock");
            assert!(matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
            ));
        } else {
            acquire.expect("dropping both readers must release the database-file lock");
        }
        return;
    }

    let dir = TempDir::new("reader-live-lock");
    let path = dir.index();
    drop(Store::open_writer(&path).unwrap());
    // Read bytes only while no connection is live: closing our own descriptor would drop its locks.
    let before = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    let first = Store::open_reader(&path).unwrap();
    let check_from_another_process = |locked: bool, phase: &str| {
        // output() synchronously reaps the child. Its descriptor cannot release the parent's locks.
        let mut child = Command::new(std::env::current_exe().unwrap());
        child.args([
            "--exact",
            "reader_lock::opening_another_reader_preserves_the_live_readers_posix_lock",
            "--nocapture",
        ]);
        child.env("CCTING_READER_LOCK_CHILD", &path);
        child.env_remove("CCTING_READER_EXPECT_LOCKED");
        if locked {
            child.env("CCTING_READER_EXPECT_LOCKED", "1");
        }
        let output = child.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{phase}: child stdout: {stdout}; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            stdout.contains("1 passed"),
            "the exact child test must run: {stdout}"
        );
    };
    check_from_another_process(true, "before opening another reader");
    let second = Store::open_reader(&path).unwrap();
    check_from_another_process(true, "after opening another reader");
    assert_eq!(first.counts().unwrap().nodes, 0);
    assert_eq!(second.counts().unwrap().nodes, 0);
    drop(second);
    drop(first);
    check_from_another_process(false, "after dropping both readers");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    assert!(!path.with_extension("db-wal").exists());
    assert!(!path.with_extension("db-shm").exists());
}

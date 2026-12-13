use host_lock_index::{writer_pid_path, IndexIdentity};
use host_lock_writer::*;
use shared::test_support::TempDir;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};
use store::location::DEFAULT_INDEX_DIR;

/// An unstamped record held by `pid`.
fn record(pid: u32) -> WriterLockInfo {
    WriterLockInfo {
        pid,
        mode: "builder".into(),
        started_at: 1,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    }
}

/// Writes `info` as JSON at `pid_path`, creating its folder.
fn put(pid_path: &Path, info: &WriterLockInfo) {
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    std::fs::write(pid_path, serde_json::to_string(info).unwrap()).unwrap();
}

/// A one-link index identity with these `dev:ino` strings.
fn identity(dir: &str, db: &str) -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: dir.into(),
        db_id: db.into(),
        db_links: 1,
    })
}

#[test]
fn marks_only_this_process_s_unready_record_at_the_given_path() {
    let tmp = TempDir::new("ready-at-path");
    let root = tmp.join("p");
    let pid_path = root.join("named/writer.pid");
    let own = WriterLockInfo {
        mode: "seed".into(),
        root: Some("/elsewhere".into()),
        ..record(std::process::id())
    };
    put(&pid_path, &own);
    mark_writer_ready_at_path(&root, &pid_path, None, || identity("11:12", "11:13")).unwrap();
    let on_disk: WriterLockInfo = serde_json::from_str(&std::fs::read_to_string(&pid_path).unwrap()).unwrap();
    assert_eq!(
        on_disk,
        WriterLockInfo {
            ready: Some(true),
            ..own
        }
    );

    let ready = WriterLockInfo {
        ready: Some(true),
        ..record(std::process::id())
    };
    let copied = WriterLockInfo {
        root: Some("/elsewhere".into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(std::process::id())
    };
    let reused = WriterLockInfo {
        pid_start: Some("another start".into()),
        ..record(std::process::id())
    };
    for (case, unchanged) in [
        ("another pid", record(1)),
        ("already ready", ready),
        ("copied", copied),
    ] {
        put(&pid_path, &unchanged);
        let before = std::fs::read(&pid_path).unwrap();
        mark_writer_ready_at_path(&root, &pid_path, None, || identity("11:12", "11:13")).unwrap();
        assert_eq!(std::fs::read(&pid_path).unwrap(), before, "{case}");
    }
    // A start-time mismatch proves PID reuse only on hosts that can read the current start.
    let known_start = ccsrv_lock::lockfile::process_start_time(reused.pid).is_some();
    put(&pid_path, &reused);
    let before = std::fs::read(&pid_path).unwrap();
    mark_writer_ready_at_path(&root, &pid_path, None, || identity("11:12", "11:13")).unwrap();
    let after = std::fs::read(&pid_path).unwrap();
    if known_start {
        assert_eq!(after, before, "reused pid");
    } else {
        assert_eq!(
            serde_json::from_slice::<WriterLockInfo>(&after).unwrap(),
            WriterLockInfo {
                ready: Some(true),
                ..reused
            }
        );
    }
    assert!(!root.join(DEFAULT_INDEX_DIR).join("writer.pid").exists());
}

#[test]
fn zit_marking_an_already_ready_writer_writes_nothing() {
    let tmp = TempDir::new("ready-again");
    let root = tmp.path.clone();
    try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
    mark_writer_ready(&root).unwrap();
    let pid_path = writer_pid_path(&root, WRITER_LOCK_FILE);
    // A fixed past instant: any rewrite installs a file stamped with the current time,
    // so the mtime check catches it even where two fast writes share a timestamp.
    let past = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    std::fs::OpenOptions::new()
        .write(true)
        .open(&pid_path)
        .unwrap()
        .set_modified(past)
        .unwrap();
    let bytes_before = std::fs::read(&pid_path).unwrap();
    #[cfg(unix)]
    let meta_before = std::fs::metadata(&pid_path).unwrap();
    mark_writer_ready(&root).unwrap();
    let meta_after = std::fs::metadata(&pid_path).unwrap();
    assert_eq!(std::fs::read(&pid_path).unwrap(), bytes_before);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(meta_after.ino(), meta_before.ino(), "writer.pid replaced");
    }
    assert_eq!(meta_after.modified().unwrap(), past);
}

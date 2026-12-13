use host_lock_writer::*;
use shared::{test_pids::dead_pid, test_support::TempDir};
use std::fs;

#[test]
fn taking_our_own_slot_again_preserves_the_stamp_and_ready_state() {
    let tmp = TempDir::new("own");
    let root = &tmp.path;
    let WriterAcquire::Acquired { pid_path, mut info } =
        try_acquire_writer_lock(root, "builder", WRITER_LOCK_FILE).unwrap()
    else {
        panic!("slot unavailable")
    };
    assert_eq!(info.pid, std::process::id());
    assert_eq!(info.ready, Some(false));
    assert_eq!(info.root.as_deref(), root.to_str());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&pid_path).unwrap().permissions().mode() & 0o777, 0o600);
    }
    mark_writer_ready(root).unwrap();
    info.ready = Some(true);
    assert_eq!(read_writer_lock(root, WRITER_LOCK_FILE), Some(info.clone()));
    assert_eq!(
        try_acquire_writer_lock(root, "seed", WRITER_LOCK_FILE).unwrap(),
        WriterAcquire::Acquired {
            pid_path: pid_path.clone(),
            info
        }
    );
    release_writer_lock(root, WRITER_LOCK_FILE);
    assert!(!pid_path.exists());
}

#[test]
fn a_live_legacy_holder_cannot_be_marked_released_or_replaced() {
    let tmp = TempDir::new("legacy");
    let path = tmp.join("writer.pid");
    let raw = r#"{"pid":1,"mode":"builder"}"#;
    fs::write(&path, raw).unwrap();
    mark_writer_ready_at_path(&tmp.path, &path, None, || None).unwrap();
    release_writer_lock_at_path(&path);
    let held = try_acquire_writer_lock_at_path(&tmp.path, &path, "builder", || None).unwrap();
    let WriterAcquire::Taken {
        existing: Some(info), ..
    } = held
    else {
        panic!("replaced a live holder")
    };
    assert_eq!(info.started_at, 0);
    assert_eq!(fs::read_to_string(path).unwrap(), raw);
}

#[test]
fn dead_malformed_and_reused_holders_can_be_replaced() {
    let tmp = TempDir::new("stale");
    let path = tmp.join("writer.pid");
    let mut records = vec![
        "broken".to_owned(),
        format!(r#"{{"pid":{},"mode":"seed"}}"#, dead_pid()),
    ];
    if ccsrv_lock::lockfile::process_start_time(std::process::id()).is_some() {
        records.push(format!(
            r#"{{"pid":{},"mode":"seed","pidStart":"obsolete"}}"#,
            std::process::id()
        ));
    }
    for raw in records {
        fs::write(&path, raw).unwrap();
        let got = try_acquire_writer_lock_at_path(&tmp.path, &path, "builder", || None).unwrap();
        assert!(matches!(got, WriterAcquire::Acquired {info, ..} if info.mode == "builder"));
        assert_eq!(
            read_writer_lock_at_path(&tmp.path, &path, None, || None).unwrap().pid,
            std::process::id()
        );
    }
}

#[test]
fn an_unreadable_lock_stays_taken_without_a_known_holder() {
    let tmp = TempDir::new("unreadable");
    let path = tmp.join("writer.pid");
    fs::create_dir(&path).unwrap();
    let got = try_acquire_writer_lock_at_path(&tmp.path, &path, "seed", || None).unwrap();
    assert!(matches!(got, WriterAcquire::Taken { existing: None, .. }));
    assert!(path.is_dir());
}

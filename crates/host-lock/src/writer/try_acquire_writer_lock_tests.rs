// codechi:test rit
use super::test_project::project;
use ::store::location::DEFAULT_INDEX_DIR;
use super::{try_acquire_writer_lock, WriterAcquire, WriterLockInfo};
use ::store::location::WRITER_LOCK_FILE;
use ::shared::test_pids::dead_pid;

#[test]
fn rit_takes_a_free_slot_and_retakes_its_own() {
    let (_tmp, root) = project("acquire-free", "p");
    let WriterAcquire::Acquired { pid_path, info } =
        try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap()
    else {
        panic!("not acquired");
    };
    assert_eq!(info.pid, std::process::id());
    assert!(pid_path.exists());
    assert!(matches!(
        try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap(),
        WriterAcquire::Acquired { .. }
    ));
}

#[test]
fn rit_a_live_holder_keeps_it_and_a_dead_or_reused_one_loses_it() {
    let (_tmp, root) = project("acquire-held", "p");
    let pid_file = root.join(DEFAULT_INDEX_DIR).join("writer.pid");
    let held = WriterLockInfo {
        pid: 1,
        mode: "builder".into(),
        started_at: 1,
        state_dir: None,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    };
    std::fs::write(&pid_file, serde_json::to_string(&held).unwrap()).unwrap();
    let taken = try_acquire_writer_lock(&root, "seed", WRITER_LOCK_FILE).unwrap();
    assert!(matches!(taken, WriterAcquire::Taken { existing: Some(ref e), .. } if e.pid == 1));
    for stale in [
        WriterLockInfo {
            pid: dead_pid(),
            ..held.clone()
        },
        WriterLockInfo {
            pid_start: Some("another start".into()),
            ..held.clone()
        },
    ] {
        std::fs::write(&pid_file, serde_json::to_string(&stale).unwrap()).unwrap();
        assert!(matches!(
            try_acquire_writer_lock(&root, "seed", WRITER_LOCK_FILE).unwrap(),
            WriterAcquire::Acquired { .. }
        ));
        std::fs::remove_file(&pid_file).unwrap();
    }
    std::fs::write(&pid_file, "broken").unwrap();
    assert!(matches!(
        try_acquire_writer_lock(&root, "seed", WRITER_LOCK_FILE).unwrap(),
        WriterAcquire::Acquired { .. }
    ));
}

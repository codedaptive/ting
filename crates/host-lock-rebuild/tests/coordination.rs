use host_lock_rebuild::{control::ReleaseOutcome, with_rebuild_locks_at_database, REBUILD_LOCK_FILE};
use host_lock_writer::WRITER_LOCK_FILE;
use shared::test_support::TempDir;
use std::fs;

#[test]
fn the_fence_precedes_release_and_the_writer_covers_work_even_on_error_or_unwind() {
    let tmp = TempDir::new("fence");
    let dir = tmp.join("selected");
    let db = dir.join("db");
    let fence = dir.join(REBUILD_LOCK_FILE);
    let writer = dir.join(WRITER_LOCK_FILE);
    for outcome in ["ok", "error", "panic"] {
        let released = std::cell::Cell::new(false);
        let worked = std::cell::Cell::new(false);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            with_rebuild_locks_at_database(
                &tmp.path,
                &db,
                Some("selected"),
                || None,
                |root| {
                    assert_eq!(root, tmp.path);
                    assert!(fence.exists() && !writer.exists());
                    released.set(true);
                    ReleaseOutcome::Released
                },
                || {
                    assert!(released.get() && fence.exists() && writer.exists());
                    worked.set(true);
                    match outcome {
                        "ok" => Ok(42),
                        "error" => Err("build failed".into()),
                        _ => panic!("unwind"),
                    }
                },
            )
        }));
        assert!(worked.get());
        match outcome {
            "ok" => assert_eq!(result.unwrap(), Ok(42)),
            "error" => assert_eq!(result.unwrap(), Err("build failed".into())),
            _ => assert!(result.is_err()),
        }
        assert!(!fence.exists() && !writer.exists());
    }
}

#[test]
fn an_unconfirmed_release_aborts_before_work_and_clears_the_fence() {
    let tmp = TempDir::new("no-release");
    let error = with_rebuild_locks_at_database(
        &tmp.path,
        &tmp.join("db"),
        None,
        || None,
        |_| ReleaseOutcome::Failed,
        || -> Result<(), String> { panic!("work ran") },
    )
    .unwrap_err();
    assert!(error.contains("did not confirm"));
    assert!(!tmp.join(REBUILD_LOCK_FILE).exists() && !tmp.join(WRITER_LOCK_FILE).exists());
}

#[test]
fn another_live_fence_blocks_release_and_another_writer_blocks_rebuild() {
    let tmp = TempDir::new("busy");
    let raw = r#"{"pid":1,"mode":"builder"}"#;
    for lock in [REBUILD_LOCK_FILE, WRITER_LOCK_FILE] {
        let path = tmp.join(lock);
        fs::write(&path, raw).unwrap();
        let mut released = false;
        let error = with_rebuild_locks_at_database(
            &tmp.path,
            &tmp.join("db"),
            None,
            || None,
            |_| {
                released = true;
                ReleaseOutcome::NoServer
            },
            || -> Result<(), String> { panic!("work ran") },
        )
        .unwrap_err();
        assert_eq!(released, lock == WRITER_LOCK_FILE);
        if released {
            assert!(error.contains("PID 1") && error.contains("daemon --stop"));
            assert!(!tmp.join(REBUILD_LOCK_FILE).exists());
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), raw);
        fs::remove_file(path).unwrap();
    }
}

// codechi:test rit
//! Tests of `with_record_lock`. Every case writes real lock files and judges real pids, so all are in `integration`.

mod integration {
    use std::cell::Cell;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, UNIX_EPOCH};

    use repo_state::git::temp_dir;

    use super::super::{record_path, with_record_lock};
    use crate::seed::live_holder::LiveHolder;

    const ROOT: &str = "/registry-test-root";

    /// In these tests a takeover and a success never sleep: the stale lock is removed and the create retried at once.
    /// The deadline is still checked after each failed create, so it only bounds a hang and is set well past any
    /// stall a test run should see.
    const HANG_GUARD: Duration = Duration::from_secs(60);

    fn lock_path(state: &Path) -> PathBuf {
        let mut path = record_path(state, ROOT).into_os_string();
        path.push(".lock");
        PathBuf::from(path)
    }

    fn stale_lock_is_taken(body: &str, old_mtime: bool) {
        let state = temp_dir("record-lock-stale");
        let lock = lock_path(&state);
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        std::fs::write(&lock, body).unwrap();
        if old_mtime {
            std::fs::File::options()
                .write(true)
                .open(&lock)
                .unwrap()
                .set_modified(UNIX_EPOCH)
                .unwrap();
        }
        let ran = Cell::new(false);
        let value = with_record_lock(&state, ROOT, HANG_GUARD, || {
            ran.set(true);
            assert!(lock.exists());
            Ok(37)
        })
        .unwrap();
        assert!(ran.get());
        assert_eq!(value, 37);
        assert!(!lock.exists());
    }

    #[test]
    fn rit_s124_dead_pid_lock_is_taken_over() {
        stale_lock_is_taken("4000000000\n", false);
    }

    #[test]
    fn rit_s124_own_pid_lock_is_taken_over() {
        stale_lock_is_taken(&format!("{}\n", std::process::id()), false);
    }

    #[test]
    fn rit_s124_old_unparseable_pid_lock_is_taken_over() {
        stale_lock_is_taken("not a pid\n", true);
    }

    #[test]
    fn rit_s124_fresh_unparseable_pid_lock_is_not_taken() {
        let state = temp_dir("record-lock-fresh");
        let lock = lock_path(&state);
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        std::fs::write(&lock, "not a pid\n").unwrap();
        let ran = Cell::new(false);
        let error = with_record_lock(&state, ROOT, Duration::from_millis(3), || {
            ran.set(true);
            Ok(())
        })
        .unwrap_err();
        assert!(error.to_string().contains(lock.to_str().unwrap()), "{error}");
        assert!(!ran.get());
        assert_eq!(std::fs::read_to_string(lock).unwrap(), "not a pid\n");
    }

    #[test]
    fn rit_s124_replaced_lock_is_not_removed() {
        let state = temp_dir("record-lock-replaced");
        let lock = lock_path(&state);
        let value = with_record_lock(&state, ROOT, HANG_GUARD, || {
            std::fs::write(&lock, "replacement lock body")?;
            Ok(42)
        })
        .unwrap();
        assert_eq!(value, 42);
        assert_eq!(std::fs::read_to_string(lock).unwrap(), "replacement lock body");
    }

    #[test]
    fn rit_a_lock_a_live_other_process_holds_is_an_error_and_is_left_byte_for_byte() {
        let dir = temp_dir("record-lock-live-other");
        let root = "/x/worktree";
        let holder = LiveHolder::start();
        let mut name = record_path(&dir, root).into_os_string();
        name.push(".lock");
        let lock = std::path::PathBuf::from(name);
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        let body = format!("{}\n2026-11-13T00:00:00.000Z", holder.pid());
        std::fs::write(&lock, &body).unwrap();
        let ran = Cell::new(false);
        let error = with_record_lock(&dir, root, Duration::from_millis(50), || {
            ran.set(true);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("The project registry record of {root} is locked by another process ({})", lock.display())
        );
        assert!(!ran.get(), "nothing runs under another process's lock");
        assert_eq!(std::fs::read_to_string(&lock).unwrap(), body);
    }
}

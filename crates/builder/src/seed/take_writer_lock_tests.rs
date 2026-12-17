// codechi:test rit
//! Tests of `take_writer_lock`: unit cases at the top level; cases that need a second live process or connection in `mod integration`.

use host_lock::writer::{read_writer_lock, release_writer_lock, writer_pid_path, WRITER_LOCK_FILE};
use repo_state::git::temp_dir;
use super::take_writer_lock::{take_writer_lock, try_writer_lock_once};

#[test]
fn rit_s124_free_writer_lock_is_taken_and_released() {
    let root = temp_dir("free-seed-lock");
    assert!(take_writer_lock(&root, None).unwrap());
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).unwrap().pid, std::process::id());
    release_writer_lock(&root, WRITER_LOCK_FILE);
    assert!(!writer_pid_path(&root, WRITER_LOCK_FILE).exists());
}

#[test]
fn rit_s124_own_writer_lock_is_not_taken_or_released_on_one_try() {
    let root = temp_dir("own-seed-lock");
    assert!(take_writer_lock(&root, None).unwrap());
    let path = writer_pid_path(&root, WRITER_LOCK_FILE);
    let before = std::fs::read(&path).unwrap();
    assert!(try_writer_lock_once(&root, None).is_none());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    release_writer_lock(&root, WRITER_LOCK_FILE);
}

mod integration {
    use host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};
    use repo_state::git::temp_dir;

    use super::super::live_holder::LiveHolder;
    use super::super::take_writer_lock::take_writer_lock;

    #[test]
    fn rit_a_lock_a_live_other_process_holds_is_a_miss_and_stays_its_own() {
        let dir = temp_dir("take-lock-live-other");
        let root = dir.join("worktree");
        let holder = LiveHolder::start();
        let record = holder.holds_writer_lock(&root);
        assert_eq!(take_writer_lock(&root, None), Ok(false));
        assert_eq!(std::fs::read(writer_pid_path(&root, WRITER_LOCK_FILE)).unwrap(), record);
    }
}

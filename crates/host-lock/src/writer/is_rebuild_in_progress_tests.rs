// codechi:test rit
use super::test_project::project;
use ::store::location::DEFAULT_INDEX_DIR;
use super::{is_rebuild_in_progress, try_acquire_writer_lock};
use ::store::location::REBUILD_LOCK_FILE;
use ::shared::test_pids::dead_pid;

#[test]
fn rit_only_another_live_process_rebuilding_counts() {
    let (_tmp, root) = project("rebuild", "p");
    let lock = root.join(DEFAULT_INDEX_DIR).join("rebuild.pid");
    assert!(!is_rebuild_in_progress(&root));
    std::fs::write(&lock, "{\"pid\": 1, \"mode\": \"rebuild\"}").unwrap();
    assert!(is_rebuild_in_progress(&root));
    std::fs::write(
        &lock,
        format!("{{\"pid\": {}, \"mode\": \"rebuild\"}}", dead_pid()),
    )
    .unwrap();
    assert!(!is_rebuild_in_progress(&root));
    std::fs::remove_file(&lock).unwrap();
    try_acquire_writer_lock(&root, "rebuild", REBUILD_LOCK_FILE).unwrap();
    assert!(!is_rebuild_in_progress(&root));
}

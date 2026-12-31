// codechi:test zit
use super::test_project::project;
use ::store::location::DEFAULT_INDEX_DIR;
use super::{release_writer_lock, try_acquire_writer_lock};
use ::store::location::WRITER_LOCK_FILE;

#[test]
fn rit_releases_only_its_own_lock() {
    let (_tmp, root) = project("release", "p");
    let pid_file = root.join(DEFAULT_INDEX_DIR).join("writer.pid");
    std::fs::write(&pid_file, "{\"pid\": 1, \"mode\": \"builder\"}").unwrap();
    release_writer_lock(&root, WRITER_LOCK_FILE);
    assert!(pid_file.exists());
    std::fs::remove_file(&pid_file).unwrap();
    try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
    release_writer_lock(&root, WRITER_LOCK_FILE);
    assert!(!pid_file.exists());
}

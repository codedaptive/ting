// codechi:test zit
use super::test_project::project;
use ::store::location::DEFAULT_INDEX_DIR;
use super::read_writer_lock;
use ::store::location::REBUILD_LOCK_FILE;

#[test]
fn rit_no_lock_or_a_broken_one_reads_as_no_holder() {
    let (_tmp, root) = project("read-writer", "p");
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    std::fs::write(root.join(DEFAULT_INDEX_DIR).join("rebuild.pid"), "x").unwrap();
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    std::fs::write(
        root.join(DEFAULT_INDEX_DIR).join("rebuild.pid"),
        "{\"pid\": 1, \"mode\": \"rebuild\"}",
    )
    .unwrap();
    assert_eq!(
        read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().mode,
        "rebuild"
    );
}

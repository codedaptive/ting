// codechi:test zut
use super::REBUILD_LOCK_FILE;

#[test]
fn names_the_forks_file() {
    assert_eq!(REBUILD_LOCK_FILE, "rebuild.pid");
}

// codechi:test zut
use super::WRITER_LOCK_FILE;

#[test]
fn names_the_forks_file() {
    assert_eq!(WRITER_LOCK_FILE, "writer.pid");
}

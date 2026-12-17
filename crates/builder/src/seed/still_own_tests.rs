// codechi:test zit
use super::{still_own, OwnFile};

#[test]
fn ownership_requires_same_device_inode_and_bytes() {
    let written = OwnFile { dev: 11, ino: 22, content: b"original".to_vec() };
    let same = OwnFile { dev: 11, ino: 22, content: b"original".to_vec() };
    let other_dev = OwnFile { dev: 12, ino: 22, content: b"original".to_vec() };
    let other_ino = OwnFile { dev: 11, ino: 23, content: b"original".to_vec() };
    let other_content = OwnFile { dev: 11, ino: 22, content: b"changed".to_vec() };
    assert!(still_own(&written, Some(&same)));
    assert!(!still_own(&written, Some(&other_dev)));
    assert!(!still_own(&written, Some(&other_ino)));
    assert!(!still_own(&written, Some(&other_content)));
    assert!(!still_own(&written, None));
}

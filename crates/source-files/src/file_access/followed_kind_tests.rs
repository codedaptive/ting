// codechi:test zut
use std::path::Path;

use super::followed_kind;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::EntryKind;

#[test]
fn followed_kind_in_memory() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let mut fixture = FileSourceFixture::contract();
    fixture.links.push(("fifolink".into(), "fifo".into()));
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    for (name, listed, expected) in [
        ("ten.txt", EntryKind::File, Some(EntryKind::File)),
        ("dir", EntryKind::Directory, Some(EntryKind::Directory)),
        ("link.txt", EntryKind::Symlink, Some(EntryKind::File)),
        ("dirlink", EntryKind::Symlink, Some(EntryKind::Directory)),
        ("fifo", EntryKind::Other, None),
        ("fifolink", EntryKind::Symlink, None),
        ("broken", EntryKind::Symlink, None),
        ("loop", EntryKind::Symlink, None),
    ] {
        assert_eq!(followed_kind(&files, &root.join(name), listed), expected, "{name}");
    }
}

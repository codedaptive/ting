// codechi:test zut
use std::path::Path;

use super::walked_is_dir;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::EntryKind;

#[test]
fn walked_is_dir_in_memory() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let mut fixture = FileSourceFixture::contract();
    fixture.links.push(("fifolink".into(), "fifo".into()));
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    for (name, listed, expected) in [
        ("dir", EntryKind::Directory, Some(true)),
        ("ten.txt", EntryKind::File, Some(false)),
        ("fifo", EntryKind::Other, Some(false)),
        ("fifolink", EntryKind::Symlink, Some(false)),
        ("dirlink", EntryKind::Symlink, Some(true)),
        ("link.txt", EntryKind::Symlink, Some(false)),
        ("broken", EntryKind::Symlink, None),
        ("loop", EntryKind::Symlink, None),
    ] {
        assert_eq!(walked_is_dir(&files, &root.join(name), listed), expected, "{name}");
    }
}

// codechi:test zut
use std::path::Path;

use super::entry_kind_of;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{EntryKind, FileSourceError};

#[test]
fn entry_kind_of_in_memory() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
    for (name, expected) in [
        ("dir", Ok(EntryKind::Directory)),
        ("ten.txt", Ok(EntryKind::File)),
        ("link.txt", Ok(EntryKind::File)),
        ("broken", Err(FileSourceError::NotFound)),
        ("missing", Err(FileSourceError::NotFound)),
    ] {
        assert_eq!(entry_kind_of(&files, &root.join(name)), expected, "{name}");
    }
}

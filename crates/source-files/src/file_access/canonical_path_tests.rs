// codechi:test zut
use std::path::Path;

use super::canonical_path;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn canonical_path_in_memory() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
    for (name, expected) in [
        ("ten.txt", Some(root.join("ten.txt"))),
        ("link.txt", Some(root.join("ten.txt"))),
        ("broken", None),
        ("missing", None),
    ] {
        assert_eq!(canonical_path(&files, &root.join(name)), expected, "{name}");
    }
}

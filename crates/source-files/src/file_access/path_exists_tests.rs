use std::path::Path;

use super::path_exists;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn path_exists_in_memory() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
    for (name, expected) in [
        ("dir", true),
        ("ten.txt", true),
        ("link.txt", true),
        ("broken", false),
        ("missing", false),
    ] {
        assert_eq!(path_exists(&files, &root.join(name)), expected, "{name}");
    }
}

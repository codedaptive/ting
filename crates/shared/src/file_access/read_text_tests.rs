// codechi:test zut
use std::path::Path;

use crate::{read_text, test_support::{FileSourceFixture, MemoryFileSource}};

#[test]
fn read_text_cases() {
    let root = Path::new("/mem");
    let source = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    for (path, limit, expected) in [
        ("ten.txt", 10, Some("0123456789")),
        ("bad.txt", 10, None),
        ("big.txt", 10, None),
        ("missing.txt", 10, None),
    ] {
        assert_eq!(read_text(&source, &root.join(path), limit).as_deref(), expected, "{path}");
    }
}

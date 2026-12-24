use super::source_subdirectories;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::path::Path;

#[test]
fn lists_only_directories_and_links_to_directories() {
    let root = Path::new("/p");
    let source = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    for (path, expected) in [
        ("", vec!["dir", "dirlink", "empty"]),
        ("dir", vec!["sub"]),
        ("missing", vec![]),
    ] {
        assert_eq!(
            source_subdirectories(&source, &root.join(path)),
            expected,
            "{path}"
        );
    }
}

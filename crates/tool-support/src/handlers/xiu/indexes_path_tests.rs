// codechi:test zit
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::indexes_path;

#[test]
fn indexability_reads_files_and_ignore_rules_from_the_supplied_source() {
    let root = Path::new("/indexes-test");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("src/visible.rs".into(), b"fn visible() {}".to_vec()),
        ("src/ignored.rs".into(), b"fn ignored() {}".to_vec()),
        ("src/.gitignore".into(), b"ignored.rs\n".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    for (path, expected) in [("src/visible.rs", true), ("src/ignored.rs", false)] {
        assert_eq!(indexes_path(&files, root, path), expected, "{path}");
    }
}

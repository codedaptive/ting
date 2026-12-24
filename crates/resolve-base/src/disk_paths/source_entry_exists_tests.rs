use super::source_entry_exists;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::path::Path;

#[test]
fn counts_entries_only_within_the_project_root() {
    let fixture = FileSourceFixture {
        files: vec![("root/file".into(), vec![]), ("x".into(), vec![])],
        dirs: vec!["root/dir".into()],
        links: vec![
            ("root/link".into(), "root/file".into()),
            ("root/broken".into(), "root/nowhere".into()),
        ],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let source = MemoryFileSource::from_fixture(Path::new("/p"), &fixture, None, false);
    let root = Path::new("/p/root");
    for (path, expected) in [
        ("file", true),
        ("dir", true),
        ("link", true),
        ("broken", false),
        ("missing", false),
        ("../x", false),
    ] {
        assert_eq!(source_entry_exists(&source, root, path), expected, "{path}");
    }
}

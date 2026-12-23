// codechi:test zit
use std::path::Path;

use super::{scan_directory_with, ScanConfig};
use ccvcslib::GitVcs;
use shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
#[ignore = "real git process"]
fn scan_directory_with_applies_rules_in_the_supplied_tree() {
    let root = Path::new("/nonexistent-tessera-discover/root");
    let fixture = FileSourceFixture {
        files: vec![
            (".gitignore".into(), b"skip.rs\n".to_vec()),
            ("skip.rs".into(), vec![]),
            ("keep.rs".into(), vec![]),
            ("notes.unknown".into(), vec![]),
            ("nested/.gitignore".into(), b"keep.rs\n".to_vec()),
            ("nested/keep.rs".into(), vec![]),
            ("nested/other.rs".into(), vec![]),
        ],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    for (exclude, expected) in [
        (vec![], vec!["keep.rs", "nested/other.rs"]),
        (vec!["nested/".into()], vec!["keep.rs"]),
    ] {
        let config = ScanConfig { exclude, ..ScanConfig::default() };
        assert_eq!(scan_directory_with(&GitVcs::default(), &files, root, &config, None, None), expected, "{config:?}");
    }
}

#[test]
#[ignore = "real git process"]
fn scan_directory_with_follows_a_directory_link_once() {
    let root = Path::new("/nonexistent-tessera-discover/root");
    let fixture = FileSourceFixture {
        files: vec![("target/main.rs".into(), vec![])],
        links: vec![("alias".into(), "target".into())],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    assert_eq!(scan_directory_with(&GitVcs::default(), &files, root, &ScanConfig::default(), None, None), ["alias/main.rs"]);
}

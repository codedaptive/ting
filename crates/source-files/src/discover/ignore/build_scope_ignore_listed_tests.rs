use std::path::Path;

use crate::discover::{build_scope_ignore_listed, ScanConfig};
use crate::test_support::NoRepository;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn zut_build_scope_ignore_listed_treats_supplied_directories_as_literal_prefixes() {
    let root = Path::new("/repo");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
    let scope = build_scope_ignore_listed(
        &NoRepository,
        &files,
        root,
        &ScanConfig::default(),
        Some(&[]),
        vec!["[draft]/".into(), "app/private/".into()],
    );
    assert!(scope.ignores("[draft]/a.rs"));
    assert!(!scope.ignores("d/a.rs"));
    assert!(scope.ignores("app/private/x.ts"));
    assert!(!scope.ignores("private/x.ts"));
}

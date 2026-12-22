use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::is_unnamed_source_with::is_unnamed_source_with;
use crate::is_source_file_with;

#[test]
fn lossy_names_do_not_borrow_a_named_files_shebang() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let fixture = FileSourceFixture {
        files: vec![("tool".into(), b"#!/usr/bin/python3\n".to_vec())],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    assert!(is_source_file_with(&files, "tool", None, Some(root)));
    for (path, expected) in [("tool", false), ("x.rs", true)] {
        assert_eq!(is_unnamed_source_with(&files, path, None, Some(root)), expected, "{path}");
    }
}

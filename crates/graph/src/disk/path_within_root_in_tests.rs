// codechi:test zut
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::path_within_root_in;

#[test]
fn contained_paths_use_the_supplied_source() {
    let base = Path::new("/path-test");
    let root = base.join("project");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("project/inside.rs".into(), b"inside".to_vec()));
    fixture.files.push(("outside.rs".into(), b"outside".to_vec()));
    fixture.links.push(("project/escape.rs".into(), "../outside.rs".into()));
    let files = MemoryFileSource::from_fixture(base, &fixture, None, false);
    for (path, expected) in [
        ("inside.rs", Some(root.join("inside.rs"))),
        ("../outside.rs", None),
        ("missing.rs", None),
        ("escape.rs", None),
    ] {
        assert_eq!(path_within_root_in(&files, &root, path), expected, "{path}");
    }
}

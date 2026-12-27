// codechi:test zut
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::source_files::hash_content;
use crate::project::test_project::file_record;
use super::is_stale;

#[test]
fn staleness_uses_the_supplied_source() {
    let root = Path::new("/stale-test");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("same.rs".into(), b"fn a() {}".to_vec()),
        ("other.rs".into(), b"fn b() {}".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    let mut record = file_record("same.rs", Language::Rust, 1);
    record.content_hash = hash_content("fn a() {}");
    for (path, stored, expected) in [
        ("same.rs", None, true),
        ("missing.rs", Some(&record), true),
        ("same.rs", Some(&record), false),
        ("other.rs", Some(&record), true),
    ] {
        assert_eq!(is_stale(&files, stored, &root.join(path)), expected, "{path}");
    }
}


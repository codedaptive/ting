// codechi:test zut
use super::file_matches_row::file_matches_row;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::source_files::hash_content;
use ::tool_support::project::test_project::file_record;
use std::path::Path;

#[test]
fn file_matches_row_reads_through_the_file_source() {
    let root = Path::new("/repo");
    let path = root.join("a.rs");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"hello".to_vec()));
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    let mut row = file_record("a.rs", Language::Rust, 0);
    row.size = 5;
    row.modified_at = 1;
    for (content, expected) in [("hello", true), ("jello", false)] {
        row.content_hash = hash_content(content);
        assert_eq!(file_matches_row(&files, &path, &row).unwrap(), expected, "{content}");
    }
}

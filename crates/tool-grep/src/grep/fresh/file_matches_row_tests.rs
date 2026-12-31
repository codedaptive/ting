// codechi:test rit
use super::file_matches_row::file_matches_row;
use ::source_files::hash_content;
use ::source_files::oversize_stamp;
use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use ::shared::test_support::TempDir;
use ::shared::Language;
use ::tool_support::project::test_project::file_record;
use std::time::UNIX_EPOCH;

#[test]
fn equal_size_and_mtime_are_unchanged_without_hashing() {
    let dir = TempDir::new("grep-stamp");
    let path = dir.join("a");
    std::fs::write(&path, "hello").unwrap();
    let metadata = std::fs::metadata(&path).unwrap();
    let mut row = file_record("a", Language::Typescript, 0);
    row.size = metadata.len();
    row.modified_at = i64::try_from(
        metadata
            .modified()
            .unwrap()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap();
    row.content_hash = "wrong".into();
    assert!(file_matches_row(&::source_files::DiskFileSource, &path, &row).unwrap());
}

#[test]
fn differing_stamp_uses_hash_even_when_size_is_unchanged() {
    let dir = TempDir::new("grep-hash");
    let path = dir.join("a");
    std::fs::write(&path, "hello").unwrap();
    let mut row = file_record("a", Language::Typescript, 0);
    row.size = 5;
    row.modified_at = 1;
    row.content_hash = hash_content("hello");
    assert!(file_matches_row(&::source_files::DiskFileSource, &path, &row).unwrap());
    std::fs::write(&path, "jello").unwrap();
    assert!(!file_matches_row(&::source_files::DiskFileSource, &path, &row).unwrap());
}

#[test]
fn oversize_is_checked_using_its_stamp() {
    let dir = TempDir::new("grep-oversize");
    let path = dir.join("large");
    let size = u64::try_from(MAX_SOURCE_FILE_SIZE_BYTES).unwrap() + 1;
    std::fs::File::create(&path).unwrap().set_len(size).unwrap();
    let mut row = file_record("large", Language::Typescript, 0);
    row.modified_at = 1;
    row.content_hash = hash_content(&oversize_stamp(size));
    assert!(file_matches_row(&::source_files::DiskFileSource, &path, &row).unwrap());
    row.content_hash = hash_content(&oversize_stamp(size + 1));
    assert!(!file_matches_row(&::source_files::DiskFileSource, &path, &row).unwrap());
}

#[test]
fn directory_is_not_regular_and_missing_file_is_an_error() {
    let dir = TempDir::new("grep-not-file");
    let row = file_record("missing", Language::Typescript, 0);
    assert!(!file_matches_row(&::source_files::DiskFileSource, &dir.path, &row).unwrap());
    assert!(file_matches_row(&::source_files::DiskFileSource, &dir.join("missing"), &row).is_err());
}

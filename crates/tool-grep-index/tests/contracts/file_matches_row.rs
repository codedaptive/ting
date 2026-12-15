use tool_grep_index::fresh::file_matches_row;
use source_memory::MemorySource;
use source_hash::hash_content;
use source_hash::oversize_stamp;
use source_data::MAX_SOURCE_FILE_SIZE_BYTES;
use shared_model::Language;
use std::path::Path;
use project_fake::record;

#[test]
fn equal_size_and_mtime_are_unchanged_without_hashing() {
    let mut tree = MemorySource::default();
    tree.insert("a", "hello", 1000);
    let row = record("a", Language::Typescript, "wrong", 0);
    assert!(file_matches_row(&tree, Path::new("a"), &row).unwrap());
}

#[test]
fn differing_stamp_uses_hash_even_when_size_is_unchanged() {
    let mut tree = MemorySource::default();
    tree.insert("a", "hello", 2);
    let row = record("a", Language::Typescript, "hello", 0);
    assert!(file_matches_row(&tree, Path::new("a"), &row).unwrap());
    tree.insert("a", "jello", 3);
    assert!(!file_matches_row(&tree, Path::new("a"), &row).unwrap());
}

#[test]
fn oversize_is_checked_using_its_stamp() {
    let size = MAX_SOURCE_FILE_SIZE_BYTES + 1;
    let mut tree = MemorySource::default();
    tree.insert("large", vec![0; size as usize], 2);
    let mut row = record("large", Language::Typescript, "", 0);
    row.content_hash = hash_content(&oversize_stamp(size));
    assert!(file_matches_row(&tree, Path::new("large"), &row).unwrap());
    row.content_hash = hash_content(&oversize_stamp(size + 1));
    assert!(!file_matches_row(&tree, Path::new("large"), &row).unwrap());
}

#[test]
fn directory_is_not_regular_and_missing_file_is_an_error() {
    let mut tree = MemorySource::default();
    tree.insert("dir/a", "", 1);
    let row = record("missing", Language::Typescript, "", 0);
    assert!(!file_matches_row(&tree, Path::new("dir"), &row).unwrap());
    assert!(file_matches_row(&tree, Path::new("missing"), &row).is_err());
}

#[test]
fn pre_epoch_mtime_matches_the_indexers_zero_stamp() {
    // source-files-limits::stat_of maps pre-epoch times to zero on both reads.
    let mut tree = MemorySource::default();
    tree.insert("early", "hello", 0);
    let mut row = record("early", Language::Rust, "wrong", 0);
    row.modified_at = 0;
    assert!(file_matches_row(&tree, Path::new("early"), &row).unwrap());
    row.modified_at = 1;
    assert!(!file_matches_row(&tree, Path::new("early"), &row).unwrap());
}

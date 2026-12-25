// codechi:test rit
use std::path::Path;

use super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::format_one_sidecar;
use crate::search::corpus::corpus_test_support::format_two_sidecar;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchWriter;

#[test]
fn the_reader_sees_each_stamp_with_or_without_a_new_generation() {
    let dir = TempDir::new("reader-stamp");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    assert_eq!(reader.store_revision(), None, "unstamped");

    writer.stamp_content_revision(40).unwrap();
    assert_eq!(reader.store_revision(), Some(40), "content revision, no new generation");

    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "changed", "a.ts")])
        .unwrap();
    writer.stamp_content_revision(41).unwrap();
    writer.commit().unwrap();
    assert_eq!(reader.store_revision(), Some(41), "content revision in a batch");

    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    assert_eq!(reader.store_revision(), None, "rebuilt");

    writer.stamp_content_revision(43).unwrap();
    writer.stamp(44).unwrap();
    assert_eq!(reader.store_revision(), None, "a stamp with no basis named");
}

#[test]
fn a_discarded_sidecar_vouches_for_no_revision() {
    let dir = TempDir::new("reader-stamp-discarded");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    writer.stamp_content_revision(3).unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    assert_eq!(reader.store_revision(), Some(3));
    writer.discard(&search_index_file_path(&db)).unwrap();
    assert_eq!(reader.store_revision(), None);
}

#[test]
fn an_older_format_sidecar_is_read_and_vouches_for_no_revision() {
    let cases: [(&str, fn(&Path)); 2] = [
        ("format one, no stamp column", format_one_sidecar),
        ("format two, stamped 5 with no basis", format_two_sidecar),
    ];
    for (label, write_sidecar) in cases {
        let dir = TempDir::new("reader-stamp-older-format");
        write_sidecar(&dir.join("ccting-search.db"));
        let mut reader = SearchReader::open(&search_index_file_path(&dir.join(DATABASE_FILENAME)))
            .unwrap()
            .unwrap();
        assert_eq!(reader.store_revision(), None, "{label}");
        reader.refresh().unwrap();
        assert_eq!(reader.view.unwrap().meta.documents, 2, "{label}");
    }
}

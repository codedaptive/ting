// codechi:test rit
use super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
use crate::search::corpus::corpus_test_support::format_one_sidecar;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchWriter;

#[test]
fn the_reader_sees_each_stamp_with_or_without_a_new_generation() {
    let dir = TempDir::new("reader-stamp");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    assert_eq!(reader.store_revision(), None);

    writer.stamp(40).unwrap();
    assert_eq!(reader.store_revision(), Some(40));

    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "changed", "a.ts")])
        .unwrap();
    writer.stamp(41).unwrap();
    writer.commit().unwrap();
    assert_eq!(reader.store_revision(), Some(41));

    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    assert_eq!(reader.store_revision(), None);
}

#[test]
fn a_discarded_sidecar_vouches_for_no_revision() {
    let dir = TempDir::new("reader-stamp-discarded");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    writer.stamp(3).unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    assert_eq!(reader.store_revision(), Some(3));
    writer.discard(&db).unwrap();
    assert_eq!(reader.store_revision(), None);
}

#[test]
fn a_format_one_sidecar_is_read_and_has_no_stamp() {
    let dir = TempDir::new("reader-stamp-format-one");
    format_one_sidecar(&dir.join("ccting-search.db"));
    let mut reader = SearchReader::open(&dir.join(DATABASE_FILENAME))
        .unwrap()
        .unwrap();
    assert_eq!(reader.store_revision(), None);
    assert_eq!(reader.corpus_stats().unwrap().rows, 2);
}

// codechi:test rit
//! NOTE #260: the six `SearchSink` calls over a real sidecar, and what a reader then sees.

use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::SearchSink;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchReader;

fn ids(reader: &mut SearchReader, token: &str) -> Vec<String> {
    reader
        .phrase_matches(&[token.to_string()], true)
        .unwrap()
        .ids
}

#[test]
fn rit_the_six_sink_calls_drive_the_sidecar_a_reader_sees() {
    let dir = TempDir::new("writer-sink");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    let sink: &mut dyn SearchSink = &mut writer;
    sink.rebuild(&[node("n1", "kept", "a.ts"), node("n2", "gone", "b.ts")])
        .unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    assert_eq!(ids(&mut reader, "gone"), ["n2"]);

    sink.begin().unwrap();
    sink.replace_file("a.ts", &[node("n1", "changed", "a.ts")])
        .unwrap();
    sink.remove_file("b.ts").unwrap();
    sink.commit().unwrap();
    assert!(ids(&mut reader, "kept").is_empty());
    assert_eq!(ids(&mut reader, "changed"), ["n1"]);
    assert!(ids(&mut reader, "gone").is_empty());

    sink.discard(&search_index_file_path(&db)).unwrap();
    assert!(!dir.join("ccting-search.db").exists());
    assert!(reader.refresh().is_err());
    assert!(SearchReader::open(&search_index_file_path(&db)).unwrap().is_none());
}

#[test]
fn the_stamp_goes_in_with_the_batch_and_reads_back_through_the_sink() {
    let dir = TempDir::new("writer-sink-stamp");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    let sink: &mut dyn SearchSink = &mut writer;
    assert!(sink.keeps_stamp());
    sink.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    assert_eq!(sink.stamped().unwrap(), None);
    sink.begin().unwrap();
    sink.stamp(12).unwrap();
    sink.commit().unwrap();
    assert_eq!(sink.stamped().unwrap(), Some(12));
    assert_eq!(sink.stamped_content_revision().unwrap(), None);
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    assert_eq!(reader.store_revision(), None);

    sink.begin().unwrap();
    sink.stamp_content_revision(13).unwrap();
    sink.commit().unwrap();
    assert_eq!(sink.stamped().unwrap(), Some(13));
    assert_eq!(sink.stamped_content_revision().unwrap(), Some(13));
    assert_eq!(reader.store_revision(), Some(13));
}

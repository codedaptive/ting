// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::format_one_sidecar;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn reads_back_the_committed_stamp_and_none_without_one() {
    let dir = TempDir::new("stamped");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    assert_eq!(writer.stamped().unwrap(), None);
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    assert_eq!(writer.stamped().unwrap(), None);
    writer.begin().unwrap();
    writer.stamp(8).unwrap();
    assert_eq!(writer.stamped().unwrap(), None);
    writer.commit().unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(8));
    writer.stamp_content_revision(9).unwrap();
    assert_eq!(writer.stamped().unwrap(), Some(9));
    writer.rebuild(&[node("n1", "kept", "a.ts")]).unwrap();
    assert_eq!(writer.stamped().unwrap(), None);
}

#[test]
fn a_format_one_sidecar_has_no_stamp() {
    let dir = TempDir::new("stamped-format-one");
    format_one_sidecar(&dir.join("ccting-search.db"));
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    assert_eq!(writer.stamped().unwrap(), None);
}

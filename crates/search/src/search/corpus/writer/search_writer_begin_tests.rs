// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::node;

#[test]
fn begin_reads_the_totals_the_batch_starts_from() {
    let dir = TempDir::new("writer-begin");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.begin().unwrap();
    assert_eq!(writer.batch.map(|m| m.documents), Some(0));
    writer.commit().unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    writer.begin().unwrap();
    let meta = writer.batch.unwrap();
    assert_eq!((meta.documents, meta.base_generation), (1, 1));
}

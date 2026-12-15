use crate::*;
use search_corpus_api::Fts5CorpusStats;

#[test]
fn the_totals_follow_rebuilds_and_syncs() {
    let dir = TempDir::new("reader-stats");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    writer
        .rebuild(&[node("n1", "x", "a.ts"), node("n2", "y", "b.ts")])
        .unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    // Each node: id (1), name (1), qualified name `a.ts::x` (3).
    assert_eq!(
        reader.corpus_stats().unwrap(),
        Fts5CorpusStats {
            rows: 2,
            tokens: 10
        }
    );
    writer.begin().unwrap();
    writer.remove_file("a.ts").unwrap();
    writer.commit().unwrap();
    assert_eq!(
        reader.corpus_stats().unwrap(),
        Fts5CorpusStats { rows: 1, tokens: 5 }
    );
}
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
    writer.stamp_content_revision(41).unwrap();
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
    writer.rebuild(&[]).unwrap();
    writer.stamp(4).unwrap();
    assert!(reader.refresh().is_err());
    assert_eq!(reader.store_revision(), None);
}

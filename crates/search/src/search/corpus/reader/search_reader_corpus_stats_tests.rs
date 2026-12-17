// codechi:test rit
use super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::SearchWriter;
use crate::search::rank::Fts5CorpusStats;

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

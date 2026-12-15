use search_corpus_api::{CorpusRead, PhraseMatches};
use search_reader::SearchReader;
use search_writer::SearchWriter;
use shared::test_support::TempDir;
use search_rows::node;
use store_location::DATABASE_FILENAME;
mod cases {
    mod admission;
    mod legacy;
    mod migration;
    mod phrases;
    mod revisions;
    mod vocabulary;
}
#[test]
fn postings() {
    let dir = TempDir::new("corpus-contract");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[
        node("z", "user_name", "a.ts"),
        node("a", "user_names", "a.ts"),
        node("x", "users_name", "a.ts"),
    ]).unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    search_corpus_api::contracts::corpus(&mut reader, |_| writer.discard(&db).unwrap());
}

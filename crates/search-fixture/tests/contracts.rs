use graph_api::{FileWrites, SegmentVocabReads};
use graph_data::StoreBatch;
use search_fixture::{Corpus, Vocabulary};
use search_rows::node;

#[test]
fn postings() {
    let mut corpus = Corpus::new(&[
        node("z", "user_name", "a.ts"),
        node("a", "user_names", "a.ts"),
        node("x", "users_name", "a.ts"),
    ]);
    search_corpus_api::contracts::corpus(&mut corpus, Corpus::discard);
}

#[test]
fn vocabulary() {
    graph_api::contract::segment_vocab_reads(Vocabulary::default);
}

#[test]
fn retired() {
    let words = Vocabulary::default();
    let nodes = [node("n", "readFile", "a")];
    let batch = StoreBatch { nodes: &nodes, ..Default::default() };
    words.write_batch(&batch).unwrap();
    let pairs = words.name_segment_vocab_after(None, 10).unwrap();
    assert_eq!(words.replace_file_rows(&["a"], &batch).unwrap().deleted_nodes, 1);
    assert_eq!(words.delete_file_rows("a").unwrap(), 1);
    assert_eq!(words.delete_file_rows("a").unwrap(), 0);
    assert_eq!(words.name_segment_vocab_after(None, 10).unwrap(), pairs);
}

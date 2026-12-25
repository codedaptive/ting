// codechi:test rit
use super::phrase_matches::PhraseMatches;
use super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::corpus_test_support::padded_legacy_sidecar;
use crate::search::corpus::SearchWriter;

/// The phrase answers a padded format-1 or format-2 sidecar must give (`padded_legacy_sidecar`): real node ids only.
fn assert_padded_answers(reader: &mut SearchReader) {
    assert_eq!(
        reader.phrase_matches(&tokens("alpha"), true).unwrap(),
        matches(&["n1", "n3"], 1, 1)
    );
    assert_eq!(
        reader.phrase_matches(&tokens("gamma"), false).unwrap(),
        matches(&["n2"], 1, 0)
    );
    assert_eq!(
        reader.phrase_matches(&[String::new()], true).unwrap(),
        matches(&["n1", "n2", "n3"], 2, 1)
    );
}

#[test]
fn a_padded_format_two_sidecar_matches_real_nodes_only_before_and_after_migration() {
    let dir = TempDir::new("reader-phrase-padded");
    let db = dir.join(DATABASE_FILENAME);
    padded_legacy_sidecar(&search_index_file_path(&db), 2);
    assert_padded_answers(&mut SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap());
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.begin().unwrap();
    drop(writer);
    assert_padded_answers(&mut SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap());
}

fn tokens(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

fn matches(ids: &[&str], base: usize, delta: usize) -> PhraseMatches {
    PhraseMatches {
        ids: ids.iter().map(|id| id.to_string()).collect(),
        base,
        delta,
    }
}

#[test]
fn every_token_must_match_and_only_the_last_is_a_prefix() {
    let dir = TempDir::new("reader-phrase");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    let nodes = [
        node("n1", "user_name", "a.ts"),
        node("n2", "user_names", "a.ts"),
        node("n3", "username", "a.ts"),
        node("n4", "users_name", "a.ts"),
    ];
    writer.rebuild(&nodes).unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    let found = reader.phrase_matches(&tokens("user name"), true).unwrap();
    assert_eq!(found, matches(&["n1", "n2"], 2, 0));
    let exact = reader.phrase_matches(&tokens("user name"), false).unwrap();
    assert_eq!(exact, matches(&["n1"], 1, 0));
    assert_eq!(
        reader.phrase_matches(&tokens("nothing"), true).unwrap(),
        matches(&[], 0, 0)
    );
    assert_eq!(
        reader.phrase_matches(&[], true).unwrap(),
        matches(&[], 0, 0)
    );
}

#[test]
fn synced_files_answer_from_the_delta_and_their_old_nodes_drop_out() {
    let dir = TempDir::new("reader-phrase-delta");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer
        .rebuild(&[
            node("n1", "alpha", "a.ts"),
            node("n2", "alpha", "b.ts"),
            node("n3", "alpha", "c.ts"),
        ])
        .unwrap();
    let mut reader = SearchReader::open(&search_index_file_path(&db)).unwrap().unwrap();
    assert_eq!(
        reader
            .phrase_matches(&tokens("alpha"), true)
            .unwrap()
            .ids
            .len(),
        3
    );
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "beta", "a.ts")])
        .unwrap();
    writer
        .replace_file("b.ts", &[node("n4", "alphabet", "b.ts")])
        .unwrap();
    writer.remove_file("c.ts").unwrap();
    writer.commit().unwrap();
    assert_eq!(
        reader.phrase_matches(&tokens("alpha"), true).unwrap(),
        matches(&["n4"], 0, 1)
    );
    assert_eq!(
        reader.phrase_matches(&tokens("beta"), true).unwrap(),
        matches(&["n1"], 0, 1)
    );
}

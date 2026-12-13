use crate::*;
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
    let mut writer = SearchWriter::open(&db).unwrap();
    let nodes = [
        node("n1", "user_name", "a.ts"),
        node("n2", "user_names", "a.ts"),
        node("n3", "username", "a.ts"),
        node("n4", "users_name", "a.ts"),
    ];
    writer.rebuild(&nodes).unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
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
    let mut writer = SearchWriter::open(&db).unwrap();
    writer
        .rebuild(&[
            node("n1", "alpha", "a.ts"),
            node("n2", "alpha", "b.ts"),
            node("n3", "alpha", "c.ts"),
        ])
        .unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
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

#[test]
fn a_batch_replays_in_order_and_a_moved_id_has_only_one_live_posting() {
    let dir = TempDir::new("reader-move");
    let db = dir.join(DATABASE_FILENAME);
    let mut w = SearchWriter::open(&db).unwrap();
    w.rebuild(&[node("n", "original", "a.ts")]).unwrap();
    let mut r = SearchReader::open(&db).unwrap().unwrap();
    w.begin().unwrap();
    w.replace_file("a.ts", &[node("n", "pending", "a.ts")])
        .unwrap();
    let moved = node("n", "moved", "b.ts");
    w.replace_file("b.ts", &[moved.clone(), moved.clone()])
        .unwrap();
    w.remove_file("a.ts").unwrap();
    assert_eq!(
        r.phrase_matches(&tokens("original"), false).unwrap().ids,
        ["n"]
    );
    w.commit().unwrap();
    assert_eq!(r.corpus_stats().unwrap().rows, 1);
    assert!(r
        .phrase_matches(&tokens("pending"), false)
        .unwrap()
        .ids
        .is_empty());
    assert_eq!(
        r.phrase_matches(&tokens("moved"), false).unwrap(),
        matches(&["n"], 0, 1)
    );
    w.compact(&[moved]).unwrap();
    assert_eq!(
        r.phrase_matches(&tokens("moved"), false).unwrap(),
        matches(&["n"], 1, 0)
    );
}

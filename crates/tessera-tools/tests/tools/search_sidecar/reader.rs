use super::*;

pub(super) fn rit_a_rebuild_answers_phrases_prefixes_and_totals() {
    let nodes = [
        func("n1", "parseQuery", "src/query.rs"),
        func("n2", "parse_query", "src/query.rs"),
        func("n3", "render", "src/view.rs"),
    ];
    let (_dir, _writer, mut reader) = sidecar_with("sidecar-rebuild", &nodes);
    assert_eq!(ids(&mut reader, "parse"), ["n1", "n2"]);
    assert_eq!(ids(&mut reader, "parse query"), ["n2"]);
    assert_eq!(ids(&mut reader, "view"), ["n3"]);
    assert_eq!(
        reader.expand_prefix("parse").unwrap(),
        ["parse", "parsequery"]
    );
    // Tokens per node: id, name, qualified name `src/query.rs::parseQuery`, signature `fn parseQuery()`:
    // n1 1 + 1 + 4 + 2, n2 (`parse_query` is two tokens) 1 + 2 + 5 + 3, n3 1 + 1 + 4 + 2.
    assert_eq!(
        reader.corpus_stats().unwrap(),
        Fts5CorpusStats {
            rows: 3,
            tokens: 8 + 11 + 8
        }
    );
}

pub(super) fn a_sync_is_seen_at_the_next_generation_check_and_tombstones_drop_old_hits() {
    let nodes = [func("n1", "alpha", "a.rs"), func("n2", "alpha", "b.rs")];
    let (_dir, mut writer, mut reader) = sidecar_with("sidecar-sync", &nodes);
    assert_eq!(ids(&mut reader, "alpha"), ["n1", "n2"]);
    writer.begin().unwrap();
    writer
        .replace_file(
            "a.rs",
            &[func("n1", "omega", "a.rs"), func("n3", "alphabet", "a.rs")],
        )
        .unwrap();
    writer.remove_file("b.rs").unwrap();
    writer.commit().unwrap();
    let found = reader.phrase_matches(&["alpha".to_string()], true).unwrap();
    assert_eq!(
        found,
        PhraseMatches {
            ids: vec!["n3".into()],
            base: 0,
            delta: 1
        }
    );
    assert_eq!(ids(&mut reader, "omega"), ["n1"]);
    assert_eq!(reader.corpus_stats().unwrap().rows, 2);
}

pub(super) fn a_missing_sidecar_is_no_sidecar() {
    let dir = TempDir::new("sidecar-missing");
    let db = dir.join(::store::location::DATABASE_FILENAME);
    assert!(SearchReader::open(&db).unwrap().is_none());
    assert!(!search_sidecar_path(&db).exists());
}

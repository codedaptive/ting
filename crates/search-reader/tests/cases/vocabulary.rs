use crate::*;

#[test]
fn a_prefix_expands_to_every_term_it_starts_and_no_other() {
    let dir = TempDir::new("reader-expand");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    // U+F0000 is private use (Co), a token character beyond U+FFFF.
    let nodes = [
        node("n1", "get", "a.ts"),
        node("n2", "getter", "a.ts"),
        node("n3", "gesture", "a.ts"),
        node("n4", "get\u{F0000}x", "a.ts"),
    ];
    writer.rebuild(&nodes).unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    assert_eq!(
        reader.expand_prefix("get").unwrap(),
        ["get", "getter", "get\u{F0000}x"]
    );
    assert_eq!(reader.expand_prefix("ge").unwrap().len(), 4);
    assert!(reader.expand_prefix("gz").unwrap().is_empty());
}

#[test]
fn base_and_delta_terms_join_once_each_in_order() {
    let dir = TempDir::new("reader-expand-union");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[node("n1", "alpha", "a.ts")]).unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    writer.begin().unwrap();
    writer
        .replace_file(
            "b.ts",
            &[node("n2", "alphabet", "b.ts"), node("n3", "alpha", "b.ts")],
        )
        .unwrap();
    writer.commit().unwrap();
    assert_eq!(reader.expand_prefix("alph").unwrap(), ["alpha", "alphabet"]);
}

#[test]
fn a_term_only_a_replaced_delta_node_held_no_longer_expands() {
    let dir = TempDir::new("reader-expand-replaced");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[node("n1", "alpha", "a.ts")]).unwrap();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "zebrafish", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert_eq!(reader.expand_prefix("zebra").unwrap(), ["zebrafish"]);
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "yak", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert!(reader.expand_prefix("zebra").unwrap().is_empty());
}

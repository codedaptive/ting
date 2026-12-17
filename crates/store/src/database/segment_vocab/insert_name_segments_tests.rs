// codechi:test zit
use super::insert_name_segments::insert_name_segments;
use super::test_memory::{memory_rows, text};
use crate::database::query::ascending::ascending;

fn vocab(rows: &dyn persistence_kit::RowStore) -> Vec<(String, String)> {
    let order = ascending("name_segment_vocab", &["segment", "name"]);
    let found = rows.query_projected("name_segment_vocab", &["segment", "name"], None, &order, None, None).unwrap();
    found.iter().map(|row| (text(row, "segment"), text(row, "name"))).collect()
}

// A repeat keeping one row is SQLite's primary key at work, which the in-memory rows do not model: the
// node-write integration test `zit_segment_vocab_batch_excludes_files_imports_empty_and_deduplicates` covers it
// on a real store.
#[test]
fn zut_segment_vocab_one_row_per_segment_of_each_name() {
    let (_kit, rows) = memory_rows();
    insert_name_segments(rows.as_ref(), "OrderStateMachine").unwrap();
    insert_name_segments(rows.as_ref(), "HTMLParser").unwrap();
    let expected = [
        ("html", "HTMLParser"),
        ("machine", "OrderStateMachine"),
        ("order", "OrderStateMachine"),
        ("parser", "HTMLParser"),
        ("state", "OrderStateMachine"),
    ];
    let expected: Vec<(String, String)> = expected.iter().map(|(s, n)| (s.to_string(), n.to_string())).collect();
    assert_eq!(vocab(rows.as_ref()), expected);
}

#[test]
fn zut_segment_vocab_a_name_without_segments_writes_nothing() {
    let (_kit, rows) = memory_rows();
    insert_name_segments(rows.as_ref(), "x").unwrap();
    insert_name_segments(rows.as_ref(), "").unwrap();
    insert_name_segments(rows.as_ref(), "42").unwrap();
    assert!(vocab(rows.as_ref()).is_empty());
}

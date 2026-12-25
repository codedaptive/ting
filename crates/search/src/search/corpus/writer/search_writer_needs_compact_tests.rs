// codechi:test rit
use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::shared::Node;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use crate::search::corpus::corpus_test_support::node;

fn nodes(file: &str, count: usize) -> Vec<Node> {
    (0..count)
        .map(|i| node(&format!("{file}#{i}"), "word", file))
        .collect()
}

fn synced(writer: &mut SearchWriter, file: &str, count: usize) {
    writer.begin().unwrap();
    writer.replace_file(file, &nodes(file, count)).unwrap();
    writer.commit().unwrap();
}

#[test]
fn no_corpus_or_closed_connections_need_none() {
    let dir = TempDir::new("needs-compact-none");
    let db = dir.join(DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    assert!(!writer.needs_compact().unwrap());
    writer.discard(&search_index_file_path(&db)).unwrap();
    assert!(!writer.needs_compact().unwrap());
}

#[test]
fn a_delta_past_two_percent_but_under_the_floor_needs_none() {
    let dir = TempDir::new("needs-compact-floor");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&nodes("base.ts", 10)).unwrap();
    synced(&mut writer, "a.ts", 900);
    assert!(!writer.needs_compact().unwrap());
}

#[test]
fn rit_a_delta_past_the_floor_and_two_percent_needs_one_until_compacted() {
    let dir = TempDir::new("needs-compact-due");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let base = nodes("base.ts", 10);
    writer.rebuild(&base).unwrap();
    synced(&mut writer, "a.ts", 1_001);
    assert!(writer.needs_compact().unwrap());
    let mut all = base;
    all.extend(nodes("a.ts", 1_001));
    writer.compact(&all).unwrap();
    assert!(!writer.needs_compact().unwrap());
}

#[test]
fn retired_rows_count_toward_the_bound() {
    let dir = TempDir::new("needs-compact-retired");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    writer.rebuild(&nodes("a.ts", 1_001)).unwrap();
    assert!(!writer.needs_compact().unwrap());
    writer.begin().unwrap();
    writer.remove_file("a.ts").unwrap();
    writer.commit().unwrap();
    assert!(writer.needs_compact().unwrap());
}

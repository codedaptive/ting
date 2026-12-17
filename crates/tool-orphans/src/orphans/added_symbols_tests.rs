// codechi:test rit
//! Tests for added_symbols.
use super::added_symbols::added_symbols;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{file, node, FakeStore};
use tool_support::queries_shared::ChangeStatus;

#[test]
fn added_uses_declaration_range_and_whole_word_preimage() {
    let store = FakeStore { nodes: vec![
        node("old", "old", "function", "a.ts", 3, 3, "typescript"),
        node("new", "new", "function", "a.ts", 4, 4, "typescript"),
        node("overlap", "overlap", "function", "a.ts", 1, 4, "typescript"),
        node("data", "value", "variable", "a.ts", 5, 5, "typescript"),
    ], ..Default::default() };
    let mut io = FakeIo::default();
    io.pre_images.insert("a.ts".into(), "old newer".into());
    let (added, unread) = added_symbols(&store, &[file("a.ts", ChangeStatus::Modified, &[(3, 5)])], &io).unwrap();
    assert_eq!(added.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["new"]);
    assert_eq!(unread, 0);
}

#[test]
fn unread_preimage_counts_once_and_deleted_adds_nothing() {
    let store = FakeStore { nodes: vec![node("a", "one", "function", "a.ts", 1, 1, "typescript"), node("b", "two", "function", "a.ts", 2, 2, "typescript"), node("c", "gone", "function", "b.ts", 1, 1, "typescript")], ..Default::default() };
    let (added, unread) = added_symbols(&store, &[file("a.ts", ChangeStatus::Renamed, &[]), file("b.ts", ChangeStatus::Deleted, &[])], &FakeIo::default()).unwrap();
    assert_eq!(added.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(unread, 1);
}

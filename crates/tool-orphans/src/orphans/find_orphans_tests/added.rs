// codechi:test rit
use crate::orphans::find_orphans;
use super::super::fake_orphans_io_tests::FakeIo;
use super::super::fake_orphans_store_tests::{file, node, FakeStore};
use tool_support::queries_shared::ChangeStatus;

#[test]
fn added_files_take_only_candidate_declaration_kinds() {
    let store = FakeStore { nodes: vec![
        node("f", "fresh", "function", "src/new.ts", 1, 2, "typescript"),
        node("c", "Thing", "class", "src/new.ts", 3, 4, "typescript"),
        node("v", "value", "variable", "src/new.ts", 5, 5, "typescript"),
        node("p", "prop", "property", "src/new.ts", 6, 6, "typescript"),
    ], ..Default::default() };
    let report = find_orphans(&store, &[file("src/new.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert_eq!(report.added, 2);
    assert_eq!(report.orphans.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["fresh", "Thing"]);
}

#[test]
fn all_declaration_kinds_and_no_data_kinds_are_candidates() {
    let kinds = ["function", "method", "class", "struct", "interface", "trait", "protocol", "enum", "type_alias", "component", "union", "constant", "field", "property", "variable"];
    let store = FakeStore { nodes: kinds.iter().zip(1u32..).map(|(kind, line)| node(kind, kind, kind, "a.ts", line, line, "typescript")).collect(), ..Default::default() };
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert_eq!(report.added, 11);
    assert_eq!(report.orphans.len(), 11);
}

#[test]
fn declaration_line_must_be_in_changed_range_and_absent_from_preimage() {
    let store = FakeStore { nodes: vec![
        node("a", "old", "function", "src/m.ts", 3, 4, "typescript"),
        node("b", "new", "function", "src/m.ts", 5, 6, "typescript"),
        node("c", "outside", "function", "src/m.ts", 8, 9, "typescript"),
        node("d", "overlap", "function", "src/m.ts", 1, 5, "typescript"),
    ], ..Default::default() };
    let mut io = FakeIo::default();
    io.pre_images.insert("src/m.ts".into(), "function old() {}\n// newer".into());
    let report = find_orphans(&store, &[file("src/m.ts", ChangeStatus::Modified, &[(3, 6)])], &io).unwrap();
    assert_eq!(report.added, 1);
    assert_eq!(report.orphans.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["new"]);
    assert_eq!(report.pre_image_unread, 0);
}

#[test]
fn modified_or_renamed_without_ranges_checks_the_whole_file() {
    let store = FakeStore { nodes: vec![
        node("a", "kept", "function", "new.ts", 2, 2, "typescript"),
        node("b", "fresh", "function", "new.ts", 7, 7, "typescript"),
    ], ..Default::default() };
    let mut io = FakeIo::default();
    io.pre_images.insert("new.ts".into(), "function kept() {}".into());
    for status in [ChangeStatus::Modified, ChangeStatus::Renamed] {
        let report = find_orphans(&store, &[file("new.ts", status, &[])], &io).unwrap();
        assert_eq!(report.added, 1);
        assert_eq!(report.orphans[0].name, "fresh");
    }
}

#[test]
fn unread_preimage_is_counted_once_per_file_and_candidates_remain_added() {
    let store = FakeStore { nodes: vec![
        node("a", "alpha", "function", "m.ts", 2, 2, "typescript"),
        node("b", "beta", "function", "m.ts", 4, 4, "typescript"),
    ], ..Default::default() };
    let report = find_orphans(&store, &[file("m.ts", ChangeStatus::Modified, &[(1, 5)])], &FakeIo::default()).unwrap();
    assert_eq!(report.added, 2);
    assert_eq!(report.pre_image_unread, 1);
    assert_eq!(report.orphans.len(), 2);
}

#[test]
fn orphans_sort_by_path_then_declaration_line() {
    let store = FakeStore { nodes: vec![
        node("z", "z", "function", "z.ts", 1, 1, "typescript"),
        node("b", "second", "function", "a.ts", 9, 9, "typescript"),
        node("a", "first", "function", "a.ts", 2, 2, "typescript"),
    ], ..Default::default() };
    let report = find_orphans(&store, &[file("z.ts", ChangeStatus::Added, &[]), file("a.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert_eq!(report.orphans.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["first", "second", "z"]);
}

// codechi:test rit
use super::fake_reads_tests::{edge, ids, node, Reads};
use super::incoming_uses_over::incoming_uses_over;
use crate::orphans::IncomingUse;
use shared::EdgeKind;

#[test]
fn an_edge_with_no_line_takes_its_source_start_line() {
    let mut src = node("src", "Caller", "function", "caller.rs");
    src.start_line = 30; src.end_line = 44; src.start_column = 4; src.end_column = 17;
    let reads = Reads { nodes: vec![src, node("dst", "Target", "class", "target.rs")], edges: vec![edge("src", "dst", EdgeKind::Calls)], ..Default::default() };
    assert_eq!(incoming_uses_over(&reads, &ids(&["dst"])).unwrap(), vec![
        IncomingUse { source:"src".into(), target:"dst".into(), target_path:"target.rs".into(), kind:"calls".into(), line:30, recorded_line:None, column:None, metadata:None, source_name:"Caller".into(), source_path:"caller.rs".into(), source_start:30, source_end:44, source_start_column:4, source_end_column:17 },
    ]);
}

#[test]
fn an_edge_line_and_column_are_kept_as_recorded() {
    // The source's first line is 10 (`node`), so a `line` of 10 is the fallback and anything else is the edge's own.
    let rows = [
        // (name, edge line, edge column, line, recorded_line, column)
        ("line and column recorded", Some(12), Some(8), 12, Some(12), Some(8)),
        ("line recorded, no column", Some(12), None, 12, Some(12), None),
        ("no line: the source's first line, none recorded", None, None, 10, None, None),
        ("column with no line", None, Some(5), 10, None, Some(5)),
    ];
    for (name, edge_line, edge_column, line, recorded_line, column) in rows {
        let mut used = edge("src", "dst", EdgeKind::References);
        used.line = edge_line;
        used.column = edge_column;
        let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs"), node("dst", "Target", "class", "target.rs")], edges: vec![used], ..Default::default() };
        let got = incoming_uses_over(&reads, &ids(&["dst"])).unwrap();
        assert_eq!(got.iter().map(|u| (u.line, u.recorded_line, u.column)).collect::<Vec<_>>(), vec![(line, recorded_line, column)], "{name}");
    }
}

#[test]
fn contains_exports_and_unindexed_ends_are_not_uses() {
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs"), node("dst", "Target", "class", "target.rs")], edges: vec![edge("src", "dst", EdgeKind::Contains), edge("src", "dst", EdgeKind::Exports), edge("gone", "dst", EdgeKind::Calls), edge("src", "gone", EdgeKind::Calls)], ..Default::default() };
    assert_eq!(incoming_uses_over(&reads, &ids(&["dst", "gone"])).unwrap(), vec![]);
}

#[test]
fn no_targets_read_nothing() {
    let reads = Reads::default();
    assert_eq!(incoming_uses_over(&reads, &[]).unwrap(), vec![]);
    assert_eq!(reads.calls.get(), 0);
}

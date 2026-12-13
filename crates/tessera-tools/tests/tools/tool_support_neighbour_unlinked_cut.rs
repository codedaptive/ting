//! A sectioned callers answer cut at the fork's 15,000-unit cap over a real index with failed references: the
//! unlinked-callers note, the completeness line (with its `cut-short` reason for the cap) and the `Index:` line all
//! follow the cut whole, and the cut is where `truncate_output`'s rule puts it.

use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::handlers::symbols::{neighbour_answer, NeighbourSide};
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;
use serde_json::{json, Value};

fn answer(project: &::tool_support::project::test_project::TestProject, side: NeighbourSide, args: Value) -> String {
    let result = neighbour_answer(&project.open(), args.as_object().unwrap(), side);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

fn rit_unlinked_note_survives_truncated_sectioned_callers() {
    let mut nodes = vec![
        symbol("bare", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("busy-0", NodeKind::Function, "target", "src/b.rs", 1),
        symbol("busy-1", NodeKind::Function, "target", "src/d.rs", 1),
    ];
    let mut edges = Vec::new();
    for group in 0..2 {
        for i in 0..100 {
            let id = format!("caller-{group}-{i}");
            let name = format!("caller_{group}_{i:03}_{}", "long_name_".repeat(8));
            nodes.push(symbol(&id, NodeKind::Function, &name, "src/c.rs", i + 1));
            edges.push(edge(&id, &format!("busy-{group}"), EdgeKind::Calls));
        }
    }
    let fixture = graph_project("unlinked-long-answer", &nodes, &edges);
    let db = ::store::location::database_path(fixture.root());
    let references: Vec<_> = [24, 25, 26].into_iter().map(|line| ::shared::UnresolvedReference {
        from_node_id: "caller-0-0".into(),
        reference_name: "module.target".into(),
        reference_kind: ::shared::ReferenceKind::Edge(EdgeKind::Calls),
        line,
        column: 1,
        file_path: Some("src/lib.rs".into()),
        language: None,
        candidates: None,
        row_id: None,
    }).collect();
    let writer = ::store::Store::open_writer(&db).unwrap();
    writer.write_batch(&::store::StoreBatch { references: &references, ..Default::default() }).unwrap();
    writer.close().unwrap();
    let connection = rusqlite::Connection::open(db).unwrap();
    assert_eq!(connection.execute("UPDATE unresolved_refs SET status = 'failed', name_tail = 'target'", []).unwrap(), 3);
    let count: i64 = connection.query_row(
        "SELECT count(*) FROM unresolved_refs WHERE status = 'failed' AND name_tail = 'target'",
        [],
        |row| row.get(0),
    ).unwrap();
    assert_eq!(count, 3);
    drop(connection);

    let text = answer(&fixture, NeighbourSide::Callers, json!({"symbol": "target", "limit": 100}));
    assert!(text.contains("- (no callers found in the index)"));
    assert!(text.contains("... (output truncated)"));
    assert!(text.ends_with("\n\n> 3 references named \"target\" were not linked to any definition; callers may be among them:\n> - src/lib.rs:24\n> - src/lib.rs:25\n> - src/lib.rs:26\n\nMay be missing edges: 3 unresolved references named target; cut short by the 15,000-unit output cap\nIndex: no revision write 1"), "unlinked note, completeness line or index line missing after truncation");
    let cut = text.split("\n\n> 3 references named").next().unwrap();
    // Before the busy-1 rows: header 67 + 1, blank 1, a.rs heading 34 + 1, no-callers row 33 + 1, blank 1, b.rs
    // heading 34 + 1 (174), busy-0's 100 rows of 118 + digits + 1 (12,092), blank 1, d.rs heading 34 + 1: 12,302.
    // busy-1's rows come in caller-id byte order (caller-1-0, -1, -10..-19, -2, -20..): 3 rows of 120 and 19 of 121
    // reach 14,961, and the next ends past 15,000; the last newline within it is at 14,960, past 80%, so the cut keeps
    // 14,960 units and adds the 24-unit marker.
    assert_eq!(cut.encode_utf16().count(), 14_984);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_unlinked_note_survives_truncated_sectioned_callers,
    );
}

use shared_model::{Node, NodeKind};
use graph_reader::contracts::rows::{edge, t_node};

use serde_json::json;
use shared_model::EdgeKind;
use tool_explore_flow::flow_edge_marks;

#[test]
fn flow_edge_marks_prints_the_marks_the_edge_carries() {
    let source = Node { file_path: "a.ts".into(), end_line: 2, ..t_node("alpha", NodeKind::Function) };
    let target = Node { file_path: "b.ts".into(), start_line: 3, end_line: 4, ..t_node("beta", NodeKind::Function) };
    let rows = [
        ("unmarked", None, ""),
        ("cross-file exact match", Some(json!({"resolvedBy":"exact-match","confidence":0.9})), " [name only]"),
    ];
    for (case, metadata, expected) in rows {
        let mut e = edge("alpha", "beta", EdgeKind::Calls, Some(2));
        e.metadata = metadata.map(|m| serde_json::from_value(m).unwrap());
        assert_eq!(flow_edge_marks(&e, &source, &target), expected, "{case}");
    }
}

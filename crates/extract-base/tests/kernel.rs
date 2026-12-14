#[path = "support/tables.rs"]
mod test_tables;
mod support {
    pub mod edges;
    pub mod invalid;
    pub mod nodes;
    pub mod references;
}
use crate::test_tables::TestTables;
use ::kernel::buffers::EmitOut;
use ::kernel::buffers::NONE;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use extract_base::KernelError;
use extract_base::decode::decode_tables;

fn two_nodes_one_edge_one_ref() -> EmitOut {
    let mut t = TestTables::default();
    let file = t.plain_node(0, "a.py", "file:a.py");
    let func = t.plain_node(7, "run", "function:1");
    t.tables.push_node(&file);
    t.tables.push_node(&func);
    t.tables.push_edge(&t.plain_edge(0, 1, 0));
    let r = t.plain_ref(1, 1, "print");
    t.tables.push_ref(&r);
    t.finish_with_errors(Some(r#"[{"message":"m","severity":"error"}]"#))
}

#[test]
fn table_rows_and_empty_tables_decode_with_their_reported_counts() {
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let result = decode_tables(&two_nodes_one_edge_one_ref(), "pkg/a.py", Language::Python).unwrap();
    let after = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let kinds: Vec<NodeKind> = result.nodes.iter().map(|n| n.kind).collect();
    assert_eq!(kinds, vec![NodeKind::File, NodeKind::Function]);
    assert!(result
        .nodes
        .iter()
        .all(|n| n.file_path == "pkg/a.py" && n.language == Language::Python));
    let stamp = result.nodes[0].updated_at;
    assert!(result.nodes.iter().all(|n| n.updated_at == stamp), "one timestamp per decode");
    assert!(before <= stamp && stamp <= after);
    assert_eq!(result.edges.len(), 1);
    assert_eq!(
        (result.edges[0].source.as_str(), result.edges[0].target.as_str()),
        ("file:a.py", "function:1")
    );
    assert_eq!(result.edges[0].kind, EdgeKind::Contains);
    assert_eq!(result.unresolved_references.len(), 1);
    assert_eq!(result.unresolved_references[0].from_node_id, "function:1");
    assert_eq!(
        result.unresolved_references[0].reference_kind,
        ReferenceKind::Edge(EdgeKind::Calls)
    );
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].message, "m");
    assert_eq!(
        result.duration_ms, 0.0,
        "the caller measures the duration, as the fork's decode leaves it 0"
    );

    let result = decode_tables(&TestTables::default().finish(), "a.go", Language::Go).unwrap();
    assert!(result.nodes.is_empty() && result.edges.is_empty() && result.unresolved_references.is_empty());
    assert!(result.errors.is_empty());
}

#[test]
fn a_table_shorter_than_its_row_count_is_a_decode_error() {
    for table in ["nodes", "edges", "refs"] {
        let mut out = two_nodes_one_edge_one_ref();
        match table {
            "nodes" => out.nodes.pop(),
            "edges" => out.edges.pop(),
            _ => out.refs.pop(),
        };
        assert!(
            matches!(decode_tables(&out, "a.py", Language::Python), Err(KernelError::Decode(_))),
            "{table}"
        );
    }
}

#[test]
fn an_edge_to_a_row_past_the_node_table_is_a_decode_error() {
    let mut t = TestTables::default();
    let file = t.plain_node(0, "a.py", "file:a.py");
    t.tables.push_node(&file);
    t.tables.push_edge(&t.plain_edge(0, 5, 0));
    assert!(matches!(
        decode_tables(&t.finish(), "a.py", Language::Python),
        Err(KernelError::Decode(_))
    ));
}

#[test]
fn an_edge_may_name_an_endpoint_outside_the_file_by_id() {
    let mut t = TestTables::default();
    let file = t.plain_node(0, "a.py", "file:a.py");
    t.tables.push_node(&file);
    let mut edge = t.plain_edge(0, NONE, 2);
    edge.target_id_str = t.arena.put("file:b.py");
    t.tables.push_edge(&edge);
    let result = decode_tables(&t.finish(), "a.py", Language::Python).unwrap();
    assert_eq!(result.edges[0].target, "file:b.py");
}

// codechi:test zut
use super::cold_search_nodes::cold_search_nodes;
use super::{FileBundle, FileOutcome};
use ::shared::{Language, Node, NodeKind};

fn bundle(path: &str, nodes: Vec<Node>) -> FileBundle {
    FileBundle {
        path: path.into(),
        outcome: FileOutcome::Indexed,
        nodes,
        edges: Vec::new(),
        references: Vec::new(),
        record: None,
        errors: Vec::new(),
        text: None,
    }
}

pub(super) fn node(id: &str, name: &str, path: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: path.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1,
    }
}

#[test]
fn the_search_gets_the_nodes_the_store_keeps_once_each_the_last_repeat_winning() {
    let bundles = [
        bundle("b.rs", vec![node("n2", "two", "b.rs", 1), node("n1", "one", "b.rs", 2)]),
        bundle("c.rs", vec![node("n2", "two", "c.rs", 9), node("", "empty_id", "c.rs", 3)]),
        bundle("d.rs", vec![node("n3", "", "d.rs", 4), node("n4", "no_path", "", 5)]),
    ];
    let kept: Vec<(String, String, u32)> =
        cold_search_nodes(&bundles).into_iter().map(|n| (n.id, n.file_path, n.start_line)).collect();
    assert_eq!(kept, vec![("n1".into(), "b.rs".into(), 2), ("n2".into(), "c.rs".into(), 9)]);
}

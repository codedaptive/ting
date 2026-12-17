// codechi:test rit
use super::enclosing_node::enclosing_node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn node(id: &str, kind: NodeKind, start: u32, end: u32, sc: u32, ec: u32) -> Node {
    Node {
        id: id.into(),
        kind,
        name: id.into(),
        qualified_name: id.into(),
        file_path: "x.ts".into(),
        language: Language::Typescript,
        start_line: start,
        end_line: end,
        start_column: sc,
        end_column: ec,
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
        updated_at: 0,
    }
}
fn chosen(nodes: &[Node], line: u32, column: Option<u32>) -> Option<&str> {
    enclosing_node(nodes, line, column).map(|n| n.id.as_str())
}
#[test]
fn column_containment_orders_but_does_not_filter() {
    let nodes = vec![
        node("left", NodeKind::Function, 1, 1, 0, 10),
        node("right", NodeKind::Function, 1, 1, 12, 20),
    ];
    assert_eq!(chosen(&nodes, 1, Some(3)), Some("left"));
    assert_eq!(chosen(&nodes, 1, Some(12)), Some("right"));
    assert_eq!(chosen(&nodes, 1, Some(10)), Some("right"));
    assert_eq!(chosen(&nodes, 1, None), Some("left"));
    assert_eq!(chosen(&nodes, 2, Some(3)), None);
}
#[test]
fn multiline_zero_end_column_contains_end_line() {
    let nodes = vec![
        node("a", NodeKind::Function, 1, 3, 0, 0),
        node("b", NodeKind::Function, 2, 3, 0, 2),
    ];
    assert_eq!(chosen(&nodes, 3, Some(8)), Some("a"));
    assert_eq!(chosen(&nodes, 3, None), Some("b"));
}
#[test]
fn ties_use_lines_then_columns_then_binary_id() {
    let cases = [
        (
            node("a", NodeKind::Class, 1, 9, 0, 20),
            node("z", NodeKind::Method, 2, 9, 0, 20),
            "z",
        ),
        (
            node("a", NodeKind::Class, 1, 9, 0, 20),
            node("z", NodeKind::Method, 1, 8, 0, 20),
            "z",
        ),
        (
            node("a", NodeKind::Class, 1, 8, 0, 20),
            node("z", NodeKind::Method, 1, 8, 1, 20),
            "z",
        ),
        (
            node("a", NodeKind::Class, 1, 8, 0, 20),
            node("z", NodeKind::Method, 1, 8, 0, 19),
            "z",
        ),
        (
            node("z", NodeKind::Class, 1, 8, 0, 20),
            node("A", NodeKind::Method, 1, 8, 0, 20),
            "A",
        ),
    ];
    for (a, b, want) in cases {
        assert_eq!(chosen(&[a, b], 3, Some(3)), Some(want));
    }
}
#[test]
fn non_enclosing_kinds_are_skipped() {
    for kind in [
        NodeKind::File,
        NodeKind::Import,
        NodeKind::Export,
        NodeKind::Parameter,
        NodeKind::EnumMember,
        NodeKind::Route,
    ] {
        let nodes = vec![
            node("outer", NodeKind::Function, 1, 10, 0, 0),
            node("skip", kind, 2, 3, 0, 0),
        ];
        assert_eq!(chosen(&nodes, 2, None), Some("outer"), "{kind:?}");
        assert_eq!(chosen(&nodes[1..], 2, None), None);
    }
}

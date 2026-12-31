// codechi:test zut
//! `Node` keeps CodeGraph's JSON shape: camelCase keys, absent optionals omitted.

use super::{Language, Node, NodeKind, Visibility};

fn function_node() -> Node {
    Node {
        id: "n1".into(),
        kind: NodeKind::Function,
        name: "calculateTotal".into(),
        qualified_name: "src/utils.ts::calculateTotal".into(),
        file_path: "src/utils.ts".into(),
        language: Language::Typescript,
        start_line: 3,
        end_line: 9,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: Some(Visibility::Public),
        is_exported: Some(true),
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1_700_000_000_000,
    }
}

#[test]
fn json_uses_camel_case_and_omits_absent_optionals() {
    let json = serde_json::to_value(function_node()).unwrap();
    assert_eq!(json["qualifiedName"], "src/utils.ts::calculateTotal");
    assert_eq!(json["isExported"], true);
    assert_eq!(json["kind"], "function");
    assert!(json.get("docstring").is_none());
    assert!(json.get("isAsync").is_none());
}

#[test]
fn a_node_round_trips_through_json() {
    let node = function_node();
    let back: Node = serde_json::from_str(&serde_json::to_string(&node).unwrap()).unwrap();
    assert_eq!(back, node);
}

use shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

#[test]
fn kernel_indexes_decode_to_the_same_node_and_edge_kinds() {
    let nodes: Vec<_> = NodeKind::ALL.iter().map(|kind| kind.as_str()).collect();
    let edges: Vec<_> = EdgeKind::ALL.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(nodes, kernel::buffers::NODE_KINDS.to_vec());
    assert_eq!(edges, kernel::buffers::EDGE_KINDS.to_vec());
}

#[test]
fn every_language_the_kernel_extracts_has_a_graph_representation() {
    for name in kernel::langs::LANGUAGES {
        assert!(name.parse::<Language>().is_ok(), "{name}");
    }
}

#[test]
fn a_function_value_is_a_reference_and_never_an_edge_kind() {
    assert_eq!("function_ref".parse::<ReferenceKind>(), Ok(ReferenceKind::FunctionRef));
    assert!("function_ref".parse::<EdgeKind>().is_err());
    for kind in EdgeKind::ALL {
        assert_eq!(kind.as_str().parse::<ReferenceKind>(), Ok(ReferenceKind::Edge(*kind)));
    }
}

#[test]
fn an_unspecified_modifier_stays_distinct_from_false_on_the_wire() {
    let json = serde_json::json!({
        "id": "f", "kind": "function", "name": "f", "qualifiedName": "a.ts::f",
        "filePath": "a.ts", "language": "typescript", "startLine": 1, "endLine": 1,
        "startColumn": 0, "endColumn": 8, "isAsync": false, "updatedAt": 42
    });
    let node: Node = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(node.is_async, Some(false));
    assert_eq!(node.is_static, None);
    assert_eq!(serde_json::to_value(node).unwrap(), json);
}

fn wire_names<T>(variants: &[T])
where
    T: std::fmt::Display + std::fmt::Debug + PartialEq + std::str::FromStr<Err = String>
        + serde::Serialize + serde::de::DeserializeOwned,
{
    for variant in variants {
        let name = variant.to_string();
        assert_eq!(&name.parse::<T>().unwrap(), variant);
        let json = serde_json::to_value(variant).unwrap();
        assert_eq!(json, name);
        assert_eq!(&serde_json::from_value::<T>(json).unwrap(), variant);
    }
    for invalid in ["", "not-a-variant"] {
        assert!(invalid.parse::<T>().is_err());
        assert!(serde_json::from_value::<T>(serde_json::json!(invalid)).is_err());
    }
    assert!(serde_json::from_value::<T>(serde_json::json!(42)).is_err());
}

#[test]
fn closed_names() {
    wire_names(NodeKind::ALL);
    wire_names(EdgeKind::ALL);
    wire_names(Language::ALL);
    wire_names(shared_model::Visibility::ALL);
    wire_names(shared_model::Severity::ALL);
    wire_names(shared_model::Provenance::ALL);
    let mut kinds: Vec<_> = EdgeKind::ALL.iter().copied().map(ReferenceKind::from).collect();
    kinds.push(ReferenceKind::FunctionRef);
    wire_names(&kinds);
}

#[test]
fn empty_reference() {
    let reference = shared_model::UnresolvedReference::default();
    assert_eq!(reference.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!((reference.line, reference.column), (0, 0));
    assert!(reference.from_node_id.is_empty() && reference.reference_name.is_empty());
    assert!(reference.file_path.is_none() && reference.language.is_none());
    assert!(reference.row_id.is_none() && reference.candidates.is_none());
}

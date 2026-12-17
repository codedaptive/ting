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

#[test]
fn closed_names() {
    use shared_model::{Provenance, Severity, Visibility};
    fn check<T>(values: &[T], name: impl Fn(T) -> &'static str)
    where
        T: Copy + Eq + std::fmt::Debug + std::fmt::Display + std::str::FromStr<Err = String>
            + serde::Serialize + serde::de::DeserializeOwned,
    {
        for &item in values {
            let text = name(item);
            assert_eq!(item.to_string(), text);
            assert_eq!(text.parse::<T>(), Ok(item));
            assert_eq!(serde_json::to_value(item).unwrap(), text);
            assert_eq!(serde_json::from_value::<T>(text.into()).unwrap(), item);
        }
        for invalid in ["", "no-such-kind"] {
            assert!(invalid.parse::<T>().is_err());
            assert!(serde_json::from_value::<T>(invalid.into()).is_err());
        }
        assert!(serde_json::from_value::<T>(serde_json::json!(42)).is_err());
    }
    check(EdgeKind::ALL, EdgeKind::as_str);
    check(NodeKind::ALL, NodeKind::as_str);
    check(Language::ALL, Language::as_str);
    check(Visibility::ALL, Visibility::as_str);
    check(Severity::ALL, Severity::as_str);
    check(Provenance::ALL, Provenance::as_str);
    let mut references = vec![ReferenceKind::FunctionRef];
    references.extend(EdgeKind::ALL.iter().copied().map(ReferenceKind::from));
    check(&references, ReferenceKind::as_str);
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

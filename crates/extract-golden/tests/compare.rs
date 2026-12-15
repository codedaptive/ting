use extract_golden::{matches, ordered};
use serde_json::{json, Value};
use shared_model::ExtractionResult;

fn empty_case() -> Value {
    json!({"nodes": [], "edges": [], "unresolvedReferences": [], "errors": []})
}

#[test]
fn empty() {
    let result = ExtractionResult::default();
    let mut expected = empty_case();
    assert_eq!(ordered(&result), expected);
    assert!(matches(&result, &expected));
    expected["extra"] = json!([]);
    assert!(!matches(&result, &expected));
    expected.as_object_mut().unwrap().remove("nodes");
    assert!(!matches(&result, &expected));
    let mut expected = empty_case();
    expected["edges"] = Value::Null;
    assert!(!matches(&result, &expected));
    assert!(!matches(&result, &json!({})));
}

#[test]
fn order_and_clock() {
    let mut expected = empty_case();
    let node = |name: &str| json!({
        "id":name, "name":name, "qualifiedName":name, "filePath":"a.rs", "language":"rust",
        "kind":"function", "startLine":1, "endLine":1, "startColumn":0, "endColumn":4
    });
    expected["nodes"] = json!([node("f"), node("g")]);
    let mut result = ExtractionResult::default();
    for name in ["g", "f"] {
        let mut value = node(name);
        value["updatedAt"] = json!(123);
        result.nodes.push(serde_json::from_value(value).unwrap());
    }
    assert!(matches(&result, &expected));
    assert_ne!(ordered(&result), expected);
    result.nodes.reverse();
    assert_eq!(ordered(&result), expected);
    result.nodes[0].end_column = 5;
    assert!(!matches(&result, &expected));
}

#[test]
fn multiplicity() {
    let mut expected = empty_case();
    let edge = json!({"source":"a", "target":"b", "kind":"contains"});
    expected["edges"] = json!([edge, edge]);
    let mut result = ExtractionResult::default();
    result.edges = serde_json::from_value(expected["edges"].clone()).unwrap();
    assert!(matches(&result, &expected));
    assert_eq!(ordered(&result), expected);
    result.edges.pop();
    assert!(!matches(&result, &expected));
    result.edges.push(serde_json::from_value(edge).unwrap());
    expected["edges"][1]["target"] = json!("c");
    assert!(!matches(&result, &expected));
}

#[test]
fn collections() {
    for key in ["errors", "edges", "unresolvedReferences"] {
        let mut expected = empty_case();
        expected[key] = json!([{}]);
        assert!(!matches(&ExtractionResult::default(), &expected));
    }
}

#[test]
fn node_lookup() {
    use shared_model::{Node, NodeKind};
    let mut result = ExtractionResult::default();
    assert!(extract_golden::named(&result, NodeKind::Function, "x").is_none());
    for (id, kind) in [("a", "class"), ("b", "function"), ("c", "function")] {
        let node: Node = serde_json::from_value(json!({
            "id":id, "name":"x", "qualifiedName":"x", "filePath":"x.rs", "language":"rust",
            "kind":kind, "startLine":1, "endLine":1, "startColumn":0, "endColumn":4, "updatedAt":0
        })).unwrap();
        result.nodes.push(node);
    }
    assert_eq!(extract_golden::named(&result, NodeKind::Function, "x").unwrap().id, "b");
    assert!(extract_golden::named(&result, NodeKind::Function, "X").is_none());
}

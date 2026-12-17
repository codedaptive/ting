//! A dropped edge comes back as the reference that made it, or not at all.

use resolve_base_resurrect::resurrect_ref_from_dropped_edge;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use serde_json::{json, Value};

fn edge(metadata: Option<Value>) -> Edge {
    Edge {
        source: "caller".into(),
        target: "gone".into(),
        kind: EdgeKind::Calls,
        metadata: metadata.and_then(|m| match m {
            Value::Object(map) => Some(map),
            _ => None,
        }),
        line: Some(12),
        column: Some(4),
        provenance: None,
    }
}

#[test]
fn the_stamp_gives_the_original_reference_with_the_receiver_kept() {
    let e = edge(Some(json!({"refName": "h.greet", "refKind": "references"})));
    let r = resurrect_ref_from_dropped_edge(&e, "src/a.ts", Language::Typescript).unwrap();
    assert_eq!(r.reference_name, "h.greet");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!(
        (r.from_node_id.as_str(), r.line, r.column),
        ("caller", 12, 4)
    );
    assert_eq!(r.file_path.as_deref(), Some("src/a.ts"));
    assert_eq!(r.language, Some(Language::Typescript));
    assert_eq!((r.candidates, r.row_id), (None, None));
}

#[test]
fn without_a_kind_stamp_the_edges_kind_is_used() {
    let e = edge(Some(json!({"refName": "greet"})));
    let r = resurrect_ref_from_dropped_edge(&e, "a.ts", Language::Typescript).unwrap();
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
}

#[test]
fn a_function_ref_stamp_survives() {
    let e = edge(Some(json!({"refName": "cb", "refKind": "function_ref"})));
    let r = resurrect_ref_from_dropped_edge(&e, "a.c", Language::C).unwrap();
    assert_eq!(r.reference_kind, ReferenceKind::FunctionRef);
}

#[test]
fn a_missing_line_and_column_are_zero() {
    let mut e = edge(Some(json!({"refName": "greet"})));
    (e.line, e.column) = (None, None);
    let r = resurrect_ref_from_dropped_edge(&e, "a.ts", Language::Typescript).unwrap();
    assert_eq!((r.line, r.column), (0, 0));
}

#[test]
fn no_name_stamp_drops_the_edge_silently() {
    assert!(resurrect_ref_from_dropped_edge(&edge(None), "a.ts", Language::Typescript).is_none());
    assert!(
        resurrect_ref_from_dropped_edge(&edge(Some(json!({}))), "a.ts", Language::Typescript)
            .is_none()
    );
    let empty = edge(Some(json!({"refName": ""})));
    assert!(resurrect_ref_from_dropped_edge(&empty, "a.ts", Language::Typescript).is_none());
    let not_text = edge(Some(json!({"refName": 3})));
    assert!(resurrect_ref_from_dropped_edge(&not_text, "a.ts", Language::Typescript).is_none());
}

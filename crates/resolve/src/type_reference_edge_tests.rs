// codechi:test rit
use super::type_reference_edge::type_reference_edge;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Provenance;
use serde_json::json;

#[test]
fn the_edge_references_the_type_from_the_call_site() {
    let r = uref("caller", "Helper.help", EdgeKind::Calls.into(), "B.swift", Language::Swift, 7);
    let resolved = ResolvedRef::new(&r, "member", 0.85, ResolvedBy::QualifiedName);
    let e = type_reference_edge(&resolved, "type-id", 8, 12);
    assert_eq!(e.source, "caller");
    assert_eq!(e.target, "type-id");
    assert_eq!(e.kind, EdgeKind::References);
    assert_eq!(e.line, Some(8));
    assert_eq!(e.column, Some(12));
    assert_eq!(e.provenance, Some(Provenance::Heuristic));
    let m = e.metadata.unwrap();
    assert_eq!(m.get("resolvedBy"), Some(&json!("qualified-name")));
    assert_eq!(m.get("confidence"), Some(&json!(0.85)));
    assert_eq!(m.get("typeQualified"), Some(&json!(true)));
    assert_eq!(m.get("refName"), None);
}

// codechi:test rit
use super::type_reference_edge::type_reference_edge;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Provenance;
use serde_json::json;

#[test]
fn the_edge_references_the_type_from_the_call_site() {
    let r = uref("caller", "Helper.help", EdgeKind::Calls.into(), "B.swift", Language::Swift, 7);
    let e = type_reference_edge(&r, "type-id");
    assert_eq!(e.source, "caller");
    assert_eq!(e.target, "type-id");
    assert_eq!(e.kind, EdgeKind::References);
    assert_eq!(e.line, Some(7));
    assert_eq!(e.column, Some(r.column));
    assert_eq!(e.provenance, Some(Provenance::Heuristic));
    let m = e.metadata.unwrap();
    assert_eq!(m.get("resolvedBy"), Some(&json!("type-qualified-call")));
    assert_eq!(m.get("confidence"), Some(&json!(0.8)));
    assert_eq!(m.get("refName"), None);
}

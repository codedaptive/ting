use resolve_syntax::cached_bytes_regex;
use std::sync::Arc;

#[test]
fn invalid_patterns_leave_valid_cached_patterns_available() {
    let first = cached_bytes_regex("^reuse$").unwrap();
    assert!(cached_bytes_regex("(").is_none());
    assert!(cached_bytes_regex("(").is_none());
    assert!(Arc::ptr_eq(&first, &cached_bytes_regex("^reuse$").unwrap()));
}

#[test]
fn byte_classes_accept_a_window_cut_inside_a_character() {
    let regex = cached_bytes_regex(r"<((?-u:[^;=])*)>").unwrap();
    let inner = regex.captures(b"Map<K\xC3,V> x").and_then(|c| c.get(1)).unwrap();
    assert_eq!(inner.as_bytes(), b"K\xC3,V");
    assert!(!regex.is_match(b"Map<K=V>"));
}

#[test]
fn qualified_calls_refer_to_the_type_at_the_call_site() {
    use resolve_base_model::test_support::uref;
    use shared_model::{EdgeKind, Language, Provenance, ReferenceKind};
    for (line, target) in [(0, ""), (42, "owner"), (u32::MAX, "α")] {
        let call = uref("caller", "f", ReferenceKind::Edge(EdgeKind::Calls), "a.ts", Language::Typescript, line);
        let edge = resolve_syntax::type_reference_edge(&call, target);
        assert_eq!((edge.source.as_str(), edge.target.as_str()), ("caller", target));
        assert_eq!((edge.line, edge.column), (Some(line), Some(call.column)));
        assert_eq!(edge.kind, EdgeKind::References);
        assert_eq!(edge.provenance, Some(Provenance::Heuristic));
        let metadata = edge.metadata.unwrap();
        assert_eq!(metadata["resolvedBy"], "type-qualified-call");
        assert_eq!(metadata["confidence"], 0.8);
    }
}

// codechi:test rit
//! Erlang call-site arity through the resolver's pre-filter and name matching.

use super::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

fn resolve(name: &str, file: &str) -> Option<(String, f64, ResolvedBy)> {
    let ctx = context_of(vec![node(
        "parse",
        NodeKind::Function,
        "parse_body",
        "cow_multipart::parse_body/2",
        "src/cow_multipart.erl",
        Language::Erlang,
        1,
    )]);
    let r = uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        file,
        Language::Erlang,
        5,
    );
    ReferenceResolver::new(&ctx)
        .resolve_one(&r)
        .map(|m| (m.target_node_id, m.confidence, m.resolved_by))
}

// Fork index.ts:1876-1878; name-matcher.ts:32734-32743.
#[test]
fn resolve_one_erlang_local_arity_resolves() {
    assert_eq!(
        resolve("parse_body/2", "src/cow_multipart.erl"),
        Some(("parse".into(), 0.95, ResolvedBy::ExactMatch))
    );
}

// Fork name-matcher.ts:32734-32739.
#[test]
fn resolve_one_erlang_wrong_arity_is_refused() {
    assert_eq!(resolve("parse_body/3", "src/cow_multipart.erl"), None);
}

// Fork name-matcher.ts:15271-15278 (the exact qualified-name hit).
#[test]
fn resolve_one_erlang_qualified_exact_arity_resolves() {
    assert_eq!(
        resolve("cow_multipart::parse_body/2", "src/other.erl").map(|m| m.0),
        Some("parse".into())
    );
}

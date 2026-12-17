//! Erlang call-site arity through the resolver's pre-filter and name matching.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_driver::ReferenceResolver;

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
    let r = uref("caller", name, EdgeKind::Calls.into(), file, Language::Erlang, 5);
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|m| (m.target_node_id, m.confidence, m.resolved_by))
}

#[test]
fn resolve_one_erlang_wrong_arity_is_refused() {
    let file = "src/cow_multipart.erl";
    assert_eq!(resolve("parse_body/2", file), Some(("parse".into(), 0.95, ResolvedBy::ExactMatch)));
    assert_eq!(resolve("parse_body/3", file), None);
}

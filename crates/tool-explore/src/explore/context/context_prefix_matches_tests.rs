// codechi:test rit
use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
#[test]
fn rit_lowercase_terms_can_reach_definition_prefixes() {
    let d = context_retrieval_fixture("ctx-prefix-channel");
    let mut exact = Vec::new();
    context_prefix_matches(&d.open(), &["alpha".into()], &mut exact, 3).unwrap();
    assert!(exact.iter().any(|r| r.node.name == "AlphaService"));
}

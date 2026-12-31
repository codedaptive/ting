// codechi:test rit
use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
#[test]
fn rit_exact_channel_preserves_rare_name_scores() {
    let d = context_retrieval_fixture("ctx-exact-channel");
    let hits =
        context_exact_matches(&d.open(), &["AlphaService".into()], &Default::default()).unwrap();
    assert_eq!(hits[0].node.name, "AlphaService");
    assert_eq!(hits[0].score, 21.0);
}

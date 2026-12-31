// codechi:test rit
use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
#[test]
fn rit_substring_batches_include_callable_humps_without_losing_type_matches() {
    let d = context_retrieval_fixture("ctx-substring-batches");
    let hits = context_substring_matches(&d.open(), "ProfileInfo", true).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].node.name, "getProfileInfoV2");
    assert_eq!(hits[0].score, 1.0);
}

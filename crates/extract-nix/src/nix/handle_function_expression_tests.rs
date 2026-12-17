// codechi:test zut
use super::test_support::{kinds_and_names, ref_names, run};
use ::shared::EdgeKind;

#[test]
fn a_bare_lambda_declares_nothing_and_walks_only_its_body() {
    let result = run("{ a ? h 1 }: g a");
    assert!(kinds_and_names(&result).is_empty());
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["g"]);
}

// codechi:test zut
use super::test_support::*;

#[test]
fn comments_do_not_detach_a_matching_spec_or_move_its_docstring_to_the_clause() {
    let result = run("-module(m).\n%% docs\n-spec f(atom()) -> ok.\n% clause note\nf(X) -> ok.\n");
    let f = named(&result, "f");
    assert_eq!(f.signature.as_deref(), Some("-spec f(atom()) -> ok."));
    assert_eq!(f.docstring.as_deref(), Some("docs"));
}

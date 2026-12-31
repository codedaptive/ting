// codechi:test zut
use super::*;
#[test]
fn module_members_and_arity_normalize_without_rewriting_query_filters() {
    assert_eq!(
        normalize_query_spelling("m:run/2, run/10 kind:function lang:rust").unwrap(),
        "m.run, run kind:function lang:rust"
    );
}

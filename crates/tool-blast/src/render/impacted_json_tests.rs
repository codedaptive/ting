// codechi:test zit
use super::impacted_json::impacted_json;
use crate::test_support::hit;

#[test]
fn an_unmarked_dependent_has_no_questionable_key() {
    let json = impacted_json(&hit("x", "lib/x.rs")).to_string();
    assert_eq!(
        json,
        r#"{"id":"x","name":"x","kind":"function","path":"lib/x.rs","span":"L1-L2","relation":"calls","depth":1}"#
    );
}

#[test]
fn a_marked_dependent_ends_with_questionable_true() {
    let mut h = hit("x", "lib/x.rs");
    h.questionable = true;
    h.depth = 3;
    h.relation = "imports".into();
    let json = impacted_json(&h).to_string();
    assert_eq!(
        json,
        r#"{"id":"x","name":"x","kind":"function","path":"lib/x.rs","span":"L1-L2","relation":"imports","depth":3,"questionable":true}"#
    );
}

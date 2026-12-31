// codechi:test zit
use super::*;
#[test]
fn labels_keep_boolean_precedence_and_flip_only_plain_comparisons() {
    let g = |text: &str, negated| {
        branch_guard_label(&BranchGuard {
            text: text.into(),
            negated,
        })
        .unwrap()
    };
    assert_eq!(g("a || b", false), "(a || b)");
    assert_eq!(g("err != nil", true), "err == nil");
    assert_eq!(g("!busy", true), "busy");
    assert_eq!(g("a && b", true), "!(a && b)");
    assert_eq!(g("isReady()", true), "!isReady()");
    assert_eq!(g("x is None", true), "x is not None");
}

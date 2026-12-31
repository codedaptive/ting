// codechi:test zut
use super::*;
#[test]
fn nesting_is_bounded_and_unbalanced_is_not_a_site() {
    assert_eq!(match_balanced_paren("getattr(a, f(b))", 7), Some(15));
    assert_eq!(match_balanced_paren("(unclosed", 0), None);
    assert_eq!(
        match_balanced_paren(&format!("({})", "x".repeat(400)), 0),
        None
    );
    assert_eq!(match_balanced_paren("not an opener", 0), None);
}

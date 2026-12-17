// codechi:test zut
use super::match_bracket::match_bracket;

// 4fdda779 frameworks/object-literal.ts:19-37: any closer closes any opener, strings and templates stepped over,
// -1 (here `None`) when it does not close.

#[test]
fn zut_nested_brackets() {
    assert_eq!(match_bracket("(a(b)c) d", 0), Some(6));
}

#[test]
fn zut_closer_inside_a_string_is_skipped() {
    assert_eq!(match_bracket("{ '}' }", 0), Some(6));
}

#[test]
fn zut_any_kind_closes_any_kind() {
    assert_eq!(match_bracket("(]", 0), Some(1));
}

#[test]
fn zut_unclosed_is_none() {
    assert_eq!(match_bracket("(a", 0), None);
    assert_eq!(match_bracket("('a)", 0), None);
}

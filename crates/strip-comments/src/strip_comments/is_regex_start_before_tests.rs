// codechi:test zut
//! Where a `/` can start a regex literal.

use super::is_regex_start_before;

#[test]
fn after_expression_start_punctuation() {
    for before in ["x =", "f(", "a, ", "a &&", "x ?", "[", "{ ", "a:"] {
        assert!(is_regex_start_before(before), "{before:?}");
    }
}

#[test]
fn after_a_keyword() {
    for before in ["return ", "x = typeof", "else", "a in "] {
        assert!(is_regex_start_before(before), "{before:?}");
    }
}

#[test]
fn at_the_start_of_the_text() {
    assert!(is_regex_start_before(""));
    assert!(is_regex_start_before("   "));
}

#[test]
fn not_after_an_operand_or_a_longer_word() {
    for before in ["a", "total ", "x1", "returned", "interior", "foo.bar"] {
        assert!(!is_regex_start_before(before), "{before:?}");
    }
}

#[test]
fn a_non_ascii_letter_before_a_keyword_is_a_boundary_as_in_the_fork() {
    assert!(is_regex_start_before("éreturn"));
    assert!(is_regex_start_before("é return"));
}

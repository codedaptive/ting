//! Where a `/` can start a regex literal.

use strip_comments_strings::is_regex_start_before;

#[test]
fn expression_starts_allow_regexes() {
    for before in ["x =", "f(", "a, ", "a &&", "x ?", "[", "{ ", "a:"] {
        assert!(is_regex_start_before(before), "{before:?}");
    }
    for before in ["return ", "x = typeof", "else", "a in "] {
        assert!(is_regex_start_before(before), "{before:?}");
    }
    assert!(is_regex_start_before(""));
    assert!(is_regex_start_before("   "));
}

#[test]
fn keywords_need_an_ascii_word_boundary() {
    for before in ["a", "total ", "x1", "returned", "interior", "foo.bar"] {
        assert!(!is_regex_start_before(before), "{before:?}");
    }
    assert!(is_regex_start_before("éreturn"));
    assert!(is_regex_start_before("é return"));
}

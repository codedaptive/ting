// codechi:test zut
use super::skip_regex;

#[test]
fn skips_a_regex_with_its_class_and_flags() {
    assert_eq!(skip_regex(b"/f(o)/.test(s)", 0, 14), 6);
    assert_eq!(skip_regex(b"/[/]x/gi;", 0, 9), 8);
    assert_eq!(skip_regex(br"/a\/b/ ", 0, 7), 6);
}

#[test]
fn not_a_regex_is_one_unit() {
    assert_eq!(skip_regex(b"/ a\n/", 0, 5), 1);
    assert_eq!(skip_regex(b"/ open", 0, 6), 1);
}

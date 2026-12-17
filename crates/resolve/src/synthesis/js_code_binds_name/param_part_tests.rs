// codechi:test zut
use super::param_part::param_part;

// PARAM_PART, 4fdda779 name-matcher.ts:14027-14036: `=>`, `=(?!>)`, any char but `,(){}[]<>=`, `<(?=\s)`,
// `>(?=[\s=])`, or a balanced group, PARAM_ANGLE included.

#[test]
fn arrow_and_equals() {
    assert_eq!(param_part("=> x", 0), Some(2));
    assert_eq!(param_part("= x", 0), Some(1));
}

#[test]
fn plain_char_is_one_part() {
    assert_eq!(param_part("T", 0), Some(1));
}

#[test]
fn list_punctuation_is_no_part() {
    assert_eq!(param_part(", x", 0), None);
    assert_eq!(param_part(")", 0), None);
    assert_eq!(param_part("", 0), None);
}

#[test]
fn type_arguments_hold_a_comma() {
    // `Map<K, V>`, the fork's comment at :14030.
    assert_eq!(param_part("Map<K, V>", 3), Some(9));
}

#[test]
fn spaced_comparison_is_no_bracket() {
    // `f.length > 0`, the fork's comment at :14033.
    assert_eq!(param_part("< 0", 0), Some(1));
    assert_eq!(param_part("> 0", 0), Some(1));
    assert_eq!(param_part(">= 0", 0), Some(1));
    assert_eq!(param_part(">x", 0), None);
}

#[test]
fn unclosed_type_arguments_are_no_part() {
    assert_eq!(param_part("<K", 0), None);
}

#[test]
fn function_type_arrow_inside_type_arguments() {
    assert_eq!(param_part("<() => T>", 0), Some(9));
}

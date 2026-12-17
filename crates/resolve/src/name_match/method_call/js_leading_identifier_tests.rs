// codechi:test zut
use super::js_leading_identifier::js_leading_identifier;

// Fork name-matcher.ts:21301,30953: the identifier stops at type syntax.
#[test]
fn zut_import_pin_leading_identifier_stops_at_type_arguments() {
    assert_eq!(js_leading_identifier("Logger<T>"), Some("Logger"));
}

// Fork name-matcher.ts:30953: a dotted name's head is its first segment.
#[test]
fn zut_import_pin_leading_identifier_stops_at_a_dot() {
    assert_eq!(js_leading_identifier("pino.Logger"), Some("pino"));
}

// Fork name-matcher.ts:21301,30953: `$` may start and fill an identifier.
#[test]
fn zut_import_pin_leading_identifier_takes_dollar() {
    assert_eq!(js_leading_identifier("$x"), Some("$x"));
}

// Fork name-matcher.ts:21301,30953: a digit or nothing cannot start one.
#[test]
fn zut_import_pin_leading_identifier_refuses_digit_and_empty() {
    assert_eq!(js_leading_identifier("9a"), None);
    assert_eq!(js_leading_identifier(""), None);
}

// Fork name-matcher.ts:21301,30953: a hyphen ends the identifier.
#[test]
fn zut_import_pin_leading_identifier_stops_at_a_hyphen() {
    assert_eq!(js_leading_identifier("a-b"), Some("a"));
}

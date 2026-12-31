// codechi:test zut
//! Fork `dart-libraries.ts:79`: `IDENTIFIER`.

use super::identifier_at::identifier_at;

#[test]
fn dart_reads_the_identifier_at_an_index() {
    assert_eq!(identifier_at("  $name9 rest", 2), Some("$name9"));
}

#[test]
fn dart_a_digit_starts_no_identifier() {
    assert_eq!(identifier_at("9name", 0), None);
}

#[test]
fn dart_past_the_end_is_none() {
    assert_eq!(identifier_at("ab", 2), None);
}

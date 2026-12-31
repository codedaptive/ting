// codechi:test zut
//! `split_identifier_segments`: the fork's `__tests__/identifier-segments.test.ts` (splitIdentifierSegments).

use crate::split_identifier_segments;

#[test]
fn zut_splits_camel_and_pascal_case_at_humps() {
    assert_eq!(
        split_identifier_segments("OrderStateMachine"),
        vec!["order", "state", "machine"]
    );
    assert_eq!(split_identifier_segments("userId"), vec!["user", "id"]);
}

#[test]
fn zut_handles_acronym_runs() {
    assert_eq!(
        split_identifier_segments("parseHTMLDocument"),
        vec!["parse", "html", "document"]
    );
    assert_eq!(
        split_identifier_segments("HTMLParser"),
        vec!["html", "parser"]
    );
}

#[test]
fn zut_keeps_digits_glued_to_their_word() {
    assert_eq!(
        split_identifier_segments("base64Encode"),
        vec!["base64", "encode"]
    );
    assert_eq!(
        split_identifier_segments("parseHTML5Doc"),
        vec!["parse", "html5", "doc"]
    );
}

#[test]
fn zut_splits_snake_kebab_and_dotted_names() {
    assert_eq!(
        split_identifier_segments("snake_case_name"),
        vec!["snake", "case", "name"]
    );
    assert_eq!(
        split_identifier_segments("MAX_RETRY_COUNT"),
        vec!["max", "retry", "count"]
    );
    assert_eq!(
        split_identifier_segments("checkout.service.ts"),
        vec!["checkout", "service", "ts"]
    );
    assert_eq!(
        split_identifier_segments("state-machine"),
        vec!["state", "machine"]
    );
}

#[test]
fn zut_drops_sub_minimum_and_digit_only_fragments_and_dedupes() {
    assert!(split_identifier_segments("x").is_empty());
    assert!(split_identifier_segments("42").is_empty());
    assert!(split_identifier_segments("").is_empty());
    assert_eq!(
        split_identifier_segments("getData_getData"),
        vec!["get", "data"]
    );
}

#[test]
fn zut_caps_segments_per_name_and_length() {
    let many = (b'a'..=b'o')
        .map(|c| format!("{}x", (c as char).to_ascii_uppercase()))
        .collect::<String>();
    assert_eq!(split_identifier_segments(&many).len(), 12);
    let long = "a".repeat(33);
    assert!(split_identifier_segments(&long).is_empty());
    assert_eq!(split_identifier_segments(&"a".repeat(32)).len(), 1);
}

#[test]
fn zut_splits_non_ascii_letters_by_unicode_case() {
    assert_eq!(
        split_identifier_segments("größeÄnderung"),
        vec!["größe", "änderung"]
    );
}

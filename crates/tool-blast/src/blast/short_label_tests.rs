// codechi:test zut
use super::short_label;

#[test]
fn strips_concept_prefix_and_whitespace() {
    assert_eq!(short_label("Concepts:  Cache "), "Cache");
}
#[test]
fn cuts_long_names_at_a_clause_boundary() {
    assert_eq!(
        short_label("Cache lookup with a rather long description"),
        "Cache lookup"
    );
}
#[test]
fn cuts_long_names_at_a_word_with_ellipsis() {
    assert_eq!(
        short_label("abcdefghijklmnopqrstuvwxyz abcdefghijk"),
        "abcdefghijklmnopqrstuvwxyz…"
    );
}
#[test]
fn cuts_unbroken_long_names_at_thirty() {
    assert_eq!(
        short_label("abcdefghijklmnopqrstuvwxyz123456789"),
        "abcdefghijklmnopqrstuvwxyz1234…"
    );
}

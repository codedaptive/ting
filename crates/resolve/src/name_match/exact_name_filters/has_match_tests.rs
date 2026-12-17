// codechi:test zut
//! `has_match`.

use super::has_match::has_match;

#[test]
fn pattern_matches() {
    let rows: [(&str, &str, &str, bool); 4] = [
        ("a match", r"^a+$", "aaa", true),
        ("no match", r"^a+$", "aab", false),
        ("multi-line anchor", r"(?m)^b", "a\nb", true),
        ("a pattern that does not compile", r"(", "(", false),
    ];
    for (label, pattern, text, expected) in rows {
        assert_eq!(has_match(pattern, text), expected, "{label}");
    }
}

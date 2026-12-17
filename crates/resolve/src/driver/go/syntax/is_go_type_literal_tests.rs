// codechi:test zut
use super::is_go_type_literal;

#[test]
fn literal_leads_are_whole_words() {
    // Fork name-matcher.ts:26849-26850.
    let rows = [
        ("[]T", true),
        ("map[K]V", true),
        ("chan int", true),
        ("<-chan int", true),
        ("func()", true),
        ("struct{}", true),
        ("interface{}", true),
        ("mapper", false),
        ("chanX", false),
        ("T", false),
        ("*T", false),
    ];
    for (text, want) in rows {
        assert_eq!(is_go_type_literal(text), want, "{text:?}");
    }
}

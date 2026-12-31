// codechi:test zut
use super::is_go_type_keyword;

#[test]
fn the_five_type_keywords_and_nothing_else() {
    // Fork name-matcher.ts:3343.
    for word in ["chan", "func", "interface", "map", "struct"] {
        assert!(is_go_type_keyword(word));
    }
    for word in ["int", "var", "Struct", "pkg.T", ""] {
        assert!(!is_go_type_keyword(word));
    }
}

// codechi:test zut
use super::is_cpp_paren_keyword;

#[test]
fn takes_keywords_with_a_parenthesized_operand() {
    for word in ["if", "sizeof", "__attribute__", "constexpr", "__volatile__"] {
        assert!(is_cpp_paren_keyword(word.as_bytes()), "{word}");
    }
    for word in ["int", "foo", "IF"] {
        assert!(!is_cpp_paren_keyword(word.as_bytes()), "{word}");
    }
}

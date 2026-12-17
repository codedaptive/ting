// codechi:test zut
use super::is_cpp_type_keyword;

#[test]
fn takes_the_builtin_type_keywords() {
    for word in ["void", "char8_t", "unsigned", "auto"] {
        assert!(is_cpp_type_keyword(word.as_bytes()), "{word}");
    }
    for word in ["size_t", "const", "string"] {
        assert!(!is_cpp_type_keyword(word.as_bytes()), "{word}");
    }
}

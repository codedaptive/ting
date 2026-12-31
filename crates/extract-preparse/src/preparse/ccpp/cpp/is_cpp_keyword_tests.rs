// codechi:test zut
use super::is_cpp_keyword;

#[test]
fn takes_every_keyword_group() {
    for word in ["int", "sizeof", "const", "typename", "nullptr", "xor_eq"] {
        assert!(is_cpp_keyword(word.as_bytes()), "{word}");
    }
    for word in ["value", "Int", "count_"] {
        assert!(!is_cpp_keyword(word.as_bytes()), "{word}");
    }
}

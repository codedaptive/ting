// codechi:test zut
use super::is_routine_keyword::is_routine_keyword;

#[test]
fn the_five_routine_keywords_start_a_header() {
    for word in ["procedure", "function", "constructor", "destructor", "operator"] {
        assert!(is_routine_keyword(word), "{word}");
    }
}

#[test]
fn other_words_and_other_case_do_not() {
    for word in ["Procedure", "method", "property", ""] {
        assert!(!is_routine_keyword(word), "{word}");
    }
}

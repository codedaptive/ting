// codechi:test zut
use super::first_word::{first_word, FirstWord};

#[test]
fn statement_keywords_start_a_statement() {
    for word in ["begin", "if", "raise", "inherited", "asm"] {
        assert_eq!(first_word(word), FirstWord::Statement, "{word}");
    }
}

#[test]
fn other_words_start_a_name() {
    for word in ["exit", "list", "word", "result"] {
        assert_eq!(first_word(word), FirstWord::Name, "{word}");
    }
}

#[test]
fn type_keywords_continuations_and_end_start_neither() {
    for word in ["procedure", "packed", "out", "then", "until", "end"] {
        assert_eq!(first_word(word), FirstWord::Neither, "{word}");
    }
}

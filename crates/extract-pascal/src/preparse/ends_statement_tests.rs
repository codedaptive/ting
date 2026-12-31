// codechi:test zut
use super::ends_statement::ends_statement;

#[test]
fn closing_tokens_and_plain_words_end_a_statement() {
    for last in [";", ")", "]", "^", "'", "0", "exit", "word", "end", "&do"] {
        assert!(ends_statement(last), "{last}");
    }
}

#[test]
fn heads_operators_and_other_punctuation_do_not() {
    for last in ["then", "do", "else", "and", "until", "on", ":=", ",", ".", "(", "="] {
        assert!(!ends_statement(last), "{last}");
    }
}

// codechi:test zut
//! `is_stop_word`: the fork's `STOP_WORDS` (query-utils.ts:60-78).

use crate::search::scoring::is_stop_word;

#[test]
fn knows_english_and_code_noise_words() {
    for w in [
        "the",
        "a",
        "how",
        "show",
        "implemented",
        "code",
        "function",
        "fix",
        "called",
        "happens",
    ] {
        assert!(is_stop_word(w), "{w}");
    }
}

#[test]
fn keeps_common_symbol_names_and_is_case_sensitive() {
    for w in [
        "get", "set", "add", "build", "find", "list", "test", "The", "",
    ] {
        assert!(!is_stop_word(w), "{w}");
    }
}

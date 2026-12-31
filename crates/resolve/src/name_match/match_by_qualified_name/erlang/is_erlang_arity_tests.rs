// codechi:test zut
use super::is_erlang_arity::is_erlang_arity;

// Fork name-matcher.ts:32731 (`\d{1,3}`, ASCII digits).
#[test]
fn is_erlang_arity_accepts_one_to_three_ascii_digits() {
    for text in ["0", "12", "999"] {
        assert!(is_erlang_arity(text), "{text}");
    }
}

// Fork name-matcher.ts:32731 (`\d{1,3}`, ASCII digits).
#[test]
fn is_erlang_arity_rejects_empty_long_and_non_ascii_digit_text() {
    for text in ["", "1234", "1x", "x", "١", "1 "] {
        assert!(!is_erlang_arity(text), "{text}");
    }
}

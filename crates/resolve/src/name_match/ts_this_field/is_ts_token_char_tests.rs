// codechi:test zut
use super::is_ts_token_char::is_ts_token_char;

// Fork name-matcher.ts:30127: `[\w$#]`, JavaScript's `\w` being ASCII letters, digits and `_`.
#[test]
fn zut_token_chars() {
    assert!("aZ09_$#".chars().all(is_ts_token_char));
}
// Fork :30127: punctuation, space and non-ASCII letters are not token characters.
#[test]
fn zut_non_token_chars() {
    assert!(!". :(<-é".chars().any(is_ts_token_char));
}

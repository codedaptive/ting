// codechi:test zit
//! Fork `dart-libraries.ts:207-238`: `readDirectiveTokens`.

use super::directive_token::DirectiveToken::{Condition, Punctuation, Str, Word};
use super::read_directive_tokens::read_directive_tokens;

#[test]
fn dart_tokens_run_to_the_semicolon() {
    let src = " 'a.dart' if (dart.library.io) 'b.dart' as p show x, y;rest";
    let (tokens, end) = read_directive_tokens(src, 0).expect("a directive");
    assert_eq!(
        tokens,
        vec![
            Str("a.dart".into()),
            Word("if".into()),
            Condition,
            Str("b.dart".into()),
            Word("as".into()),
            Word("p".into()),
            Word("show".into()),
            Word("x".into()),
            Punctuation(','),
            Word("y".into()),
        ]
    );
    assert_eq!(&src[end..], "rest");
}

#[test]
fn dart_a_body_first_is_no_directive() {
    assert_eq!(read_directive_tokens("(x) { }", 0), None);
    assert_eq!(read_directive_tokens("() => 1;", 0), None);
}

#[test]
fn dart_a_source_ending_before_the_semicolon_is_no_directive() {
    assert_eq!(read_directive_tokens(" 'a.dart'", 0), None);
}

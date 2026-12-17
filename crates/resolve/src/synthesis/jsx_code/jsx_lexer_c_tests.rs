// codechi:test zit
use super::jsx_lexer::JsxLexer;

#[test]
fn reads_the_char_code_or_none_past_the_end() {
    // 4fdda779 jsx-code.ts:164: `charCodeAt`; 'b' is 98, NaN past the end.
    let lexer = JsxLexer::new("ab");
    assert_eq!(lexer.c(1), 98);
    assert_eq!(lexer.c(2), u32::MAX);
}

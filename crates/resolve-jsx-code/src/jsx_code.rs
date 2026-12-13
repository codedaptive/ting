//! `jsx_code`: a JavaScript or JSX file's code with comments and literal text blanked (4fdda779 jsx-code.ts:1-26,
//! 127-129).

use crate::jsx_lexer::JsxLexer;

/// The file's code for a scan that reads JSX tags off it with a pattern: comments, the contents of string, template
/// and regex literals and JSX attribute strings blanked; JSX text, tags and `{…}` kept. Each blanked char becomes one
/// space and every line break stays, so the result has the input's chars at the same indices: the same line and
/// column, in chars, as in the source. The fork counts UTF-16 units; for ASCII, and any text without chars past
/// U+FFFF, the two agree, and for ASCII the result is byte for byte the fork's.
///
/// `None` where the fork returns null: a string still open at the end of its line, a comment, template or element
/// still open at the end of the file, braces that don't balance, a closing tag that names another element, or a `</`
/// or `/>` among code, once every element opened among code has been read again as an operator.
pub fn jsx_code(src: &str) -> Option<String> {
    JsxLexer::new(src).read()
}

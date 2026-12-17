//! `statement_end`: where a statement or declarator ends (4fdda779 frameworks/react.ts:1781-1807).

use resolve_framework_object_literal::match_bracket;
use resolve_framework_object_literal::skip_string;
use resolve_framework_object_literal::skip_js_space;
use shared_text::is_js_whitespace as is_js_space;

/// What a line can end with and still go on to the next: an operator, an opener or a `.`.
const CONTINUES_AFTER: &[u8] = b"=(,[{?:&|+-*/%<>!.";
/// What a line can start with and continue the one before.
const CONTINUES_BEFORE: &[u8] = b".?:&|+-*/%=<>,([";

/// Where the statement or declarator from `from` ends: at a `;`, a closing bracket, a `,` when `comma`, or at a line
/// break neither line continues across, where JavaScript ends a statement without a semicolon; the text's length
/// when none does, or when a bracket or string does not close.
pub fn statement_end(text: &str, from: usize, comma: bool) -> usize {
    let b = text.as_bytes();
    // The last non-blank char read; a char past ASCII is kept as its first byte, which continues nothing.
    let mut last: Option<u8> = None;
    let mut i = from;
    while i < b.len() {
        let ch = b[i];
        if matches!(ch, b'"' | b'\'' | b'`' | b'{' | b'(' | b'[') {
            let end = if matches!(ch, b'{' | b'(' | b'[') {
                match_bracket(text, i)
            } else {
                skip_string(text, i)
            };
            let Some(end) = end else {
                return b.len();
            };
            i = end + 1;
            last = Some(b[end]);
            continue;
        }
        if matches!(ch, b';' | b'}' | b')' | b']') || (comma && ch == b',') {
            return i;
        }
        if ch == b'\n' {
            let j = skip_js_space(text, i + 1);
            let next_continues = b.get(j).is_some_and(|c| CONTINUES_BEFORE.contains(c));
            if last.is_some_and(|l| !CONTINUES_AFTER.contains(&l)) && !next_continues {
                return i;
            }
            i += 1;
            continue;
        }
        let width = text
            .get(i..)
            .and_then(|rest| rest.chars().next())
            .map_or(1, |c| {
                if !is_js_space(c) {
                    last = Some(ch);
                }
                c.len_utf8()
            });
        i += width;
    }
    b.len()
}

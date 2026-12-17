//! `js_body_end`: where an arrow's or a `for` statement's body ends (4fdda779 name-matcher.ts:13856-13901).

use crate::js_block_end::js_block_end;
use shared_text::is_js_whitespace as is_js_space;

/// JS_OPERAND_END (`:13856`): a byte that ends an operand.
fn ends_operand(b: Option<&u8>) -> bool {
    b.is_some_and(|&b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b')' | b']' | b'}' | b'\'' | b'"' | b'`'))
}

/// JS_OPERAND_START (`:13857`): a byte that starts an operand.
fn starts_operand(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b'\'' | b'"' | b'`')
}

/// The offset past the JavaScript blanks from `i`.
fn past_blanks(code: &str, i: usize) -> usize {
    code.len() - code[i..].trim_start_matches(is_js_space).len()
}

/// Where the body that starts at `at` ends, or `code.len()` while it is still open at the end of `code`: a `{…}`
/// block (`js_block_end`), or an expression or statement, which a `,` or `;` ends, or the bracket closing around it,
/// or a line break between a line that ends an operand and one that starts another (no semicolon after
/// `const f = (x) => x + 1`). `at` is on a char boundary.
pub(crate) fn js_body_end(code: &str, at: usize) -> usize {
    let t = code.as_bytes();
    let mut i = past_blanks(code, at);
    if t.get(i) == Some(&b'{') {
        return js_block_end(code, i + 1);
    }
    let mut depth = 0usize;
    while i < t.len() {
        match t[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth == 0 => return i,
            b')' | b']' | b'}' => depth -= 1,
            b',' | b';' if depth == 0 => return i,
            b'\n' if depth == 0 => {
                let before = code[..i].trim_end_matches(is_js_space).len();
                let after = past_blanks(code, i + 1);
                if ends_operand(before.checked_sub(1).and_then(|b| t.get(b)))
                    && (after == t.len() || starts_operand(t[after]))
                {
                    return i;
                }
                i = after;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    t.len()
}

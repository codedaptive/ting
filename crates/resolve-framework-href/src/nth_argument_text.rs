//! The source text of one argument of a call (fork frameworks/expo-router.ts:430-463).

use crate::index_at_depth0::index_at_depth0;
use crate::match_paren::match_paren;
use crate::max_call_lines::MAX_CALL_LINES;

/// The text of the `index`th (0-based) argument of the `method(` call found at or after byte `column` of 1-based
/// `line`, reading at most [`MAX_CALL_LINES`] lines joined with `\n`. A `,` separates arguments only at depth 0,
/// outside strings and templates; an unclosed call runs to the end of the text read. `None` when the line is out of
/// range, `method` is not found or not followed by `(`, or the call has too few arguments. A `column` inside a
/// multi-byte character starts the search at the next character.
pub fn nth_argument_text<S: AsRef<str>>(
    lines: &[S],
    line: u32,
    column: u32,
    method: &str,
    index: usize,
) -> Option<String> {
    let first = (line as usize).checked_sub(1).filter(|&first| first < lines.len())?;
    let text = lines[first..(first + MAX_CALL_LINES).min(lines.len())]
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<&str>>()
        .join("\n");
    let from = (column as usize..=text.len()).find(|&at| text.is_char_boundary(at))?;
    let after_name = from + text[from..].find(method)? + method.len();
    let open = text.len() - text[after_name..].trim_start().len();
    if !text[open..].starts_with('(') {
        return None;
    }
    let mut args = match match_paren(&text, open) {
        Some(close) => &text[open + 1..close],
        None => &text[open + 1..],
    };
    for _ in 0..index {
        args = &args[index_at_depth0(args, b',', 0)? + 1..];
    }
    Some(match index_at_depth0(args, b',', 0) {
        Some(comma) => &args[..comma],
        None => args,
    }
    .to_string())
}

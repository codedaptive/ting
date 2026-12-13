//! Where a function's body ends (fork 4fdda779 src/resolution/frameworks/express.ts:461-467).

use crate::match_delim::match_delim;

/// Byte offset of the `}` closing the body of the function whose text starts at `fn_at`: the first `(` from there
/// opens its parameters, and the first `{` after their `)` opens its body. `None` when either is missing or never
/// closes.
pub(crate) fn function_body_end(text: &str, fn_at: usize) -> Option<usize> {
    let b = text.as_bytes();
    let params_open = fn_at + b.get(fn_at..)?.iter().position(|&c| c == b'(')?;
    let params_close = match_delim(text, params_open, b'(', b')')?;
    let brace_at = params_close + b[params_close..].iter().position(|&c| c == b'{')?;
    match_delim(text, brace_at, b'{', b'}')
}

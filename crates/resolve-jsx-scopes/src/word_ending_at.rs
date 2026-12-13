//! `word_ending_at`: the identifier that ends at a position (4fdda779 callback-synthesizer.ts:2543-2548).

use resolve_jsx_syntax::byte_at;
use resolve_jsx_syntax::is_id_char;

/// The run of `[\w$]` bytes before `end`, through the byte at `end`; empty when `end` is out of `code`.
pub(crate) fn word_ending_at(code: &str, end: isize) -> &str {
    let mut start = end;
    while start > 0 && is_id_char(byte_at(code, start - 1)) {
        start -= 1;
    }
    match (usize::try_from(start), usize::try_from(end + 1)) {
        (Ok(start), Ok(end)) => code.get(start..end).unwrap_or(""),
        _ => "",
    }
}

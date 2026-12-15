//! `skip_generic`: a turbofish's type arguments skipped, the const blocks among them read.

use super::{read_macro_calls, RustToken, TokenKind};

/// The index just past the `>` closing the `<` at `items[open]`. The brackets nest, `>>` closes two, and a `->`
/// closes none (`::<fn() -> u8>`), as the kernel's strip_turbofish reads them. Unclosed: the end of `items`.
/// Type syntax is skipped, but a `{ .. }` const block written as an argument is code: its calls go to `out`
/// (`f::<{ g() }>()` calls `g`).
pub(crate) fn skip_generic(
    source: &str,
    items: &[RustToken],
    open: usize,
    out: &mut Vec<(usize, String)>,
) -> usize {
    let mut depth = 0;
    for (index, token) in items.iter().enumerate().skip(open) {
        if token.kind == TokenKind::Group(b'{') {
            read_macro_calls(source, &token.children, out);
        }
        depth += match &source[token.start..token.end] {
            "<" => 1,
            "<<" => 2,
            ">" => -1,
            ">>" => -2,
            _ => 0,
        };
        if depth <= 0 {
            return index + 1;
        }
    }
    items.len()
}

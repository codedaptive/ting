//! `type_start`: where a type written in a token list begins, given the index of its last name.
//! No sibling tests file: a part of `opens_generic` and `closure_parameters`, tested through their callers
//! (`opens_generic_tests`, `read_macro_calls_tests::pattern_positions_are_not_calls`).

use super::{is_path_segment, token_is, RustToken, TokenKind};

/// Reference, pointer and trait markers written between a type's context and its name: `&`, `&&`, `*const`,
/// `*mut`, `mut`, `dyn`, `impl`.
const TYPE_MARKERS: &[&str] = &["&", "&&", "*", "const", "mut", "dyn", "impl"];

/// The index of the first token of the type whose last name is `items[name]`: back over `seg ::` pairs and a
/// leading `::`, `TYPE_MARKERS` and lifetimes. A segment is a name, a path keyword, or `$crate`, which lexes as a
/// metavariable but stands for a crate root like `crate` (`$crate::Mask<u8>`).
pub(super) fn type_start(source: &str, items: &[RustToken], name: usize) -> usize {
    let is = |index: usize, text: &str| token_is(source, items.get(index), text);
    let segment = |token: &RustToken| {
        is_path_segment(source, token)
            || (token.kind == TokenKind::Meta && &source[token.start..token.end] == "$crate")
    };
    let mut start = name;
    while let Some(previous) = start.checked_sub(1) {
        start = if is(previous, "::") && previous > 0 && segment(&items[previous - 1]) {
            previous - 1
        } else if is(previous, "::")
            || items[previous].kind == TokenKind::Lifetime
            || TYPE_MARKERS.iter().any(|marker| is(previous, marker))
        {
            previous
        } else {
            return start;
        };
    }
    start
}

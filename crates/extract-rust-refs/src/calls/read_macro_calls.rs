//! `read_macro_calls`: the calls written in one macro token tree, as (head byte, kernel name) pairs.

use super::{
    is_attribute_at, pattern_regions, read_call_chain, read_enum, token_is, RustToken, TokenKind,
    PATH_KEYWORDS,
};

/// A name right after one of these is being defined, not called: `fn helper(x: u8)`, `struct Helper(u8)`.
const DEFINITION_KEYWORDS: &[&str] = &[
    "fn", "struct", "enum", "union", "trait", "mod", "type", "impl",
];

/// Adds to `out` every call in `items`, at any depth of its groups, each at its head's byte. Attributes, the names
/// of definitions, enum variants and patterns (`pattern_regions`: match arms, `let`, `for` bindings, closure and fn
/// parameters) are skipped; macros nested in the tree are not calls, but their token trees are read. Stops when the
/// thread's stack runs low (`::kernel::stack`), whose guard then discards the whole reading.
pub(crate) fn read_macro_calls(source: &str, items: &[RustToken], out: &mut Vec<(usize, String)>) {
    if ::kernel::stack::exhausted() {
        return;
    }
    let pattern = pattern_regions(source, items);
    let mut at = 0;
    while at < items.len() {
        let token = &items[at];
        let previous = at.checked_sub(1).and_then(|index| items.get(index));
        let after_previous =
            |texts: &[&str]| texts.iter().any(|text| token_is(source, previous, text));
        let text = &source[token.start..token.end];
        let leading_path = text == "::"
            && !after_previous(&[">", ">>"])
            && items
                .get(at + 1)
                .is_some_and(|next| next.kind == TokenKind::Ident);
        at = match token.kind {
            _ if pattern[at] => at + 1,
            // A token right after `.` or `::` belongs to a chain or path a chain could not read: the `f` of
            // `<T as Tr>::f`, whose `::` follows a `>` and starts no path.
            _ if after_previous(&[".", "::"]) => at + 1,
            // A leading `::` (`::std::f()`) starts a path, as the kernel names it.
            TokenKind::Punct if leading_path => read_call_chain(source, items, at, out),
            TokenKind::Group(_) if is_attribute_at(source, items, at) => at + 1,
            TokenKind::Ident | TokenKind::Meta if after_previous(DEFINITION_KEYWORDS) => at + 1,
            TokenKind::Keyword if text == "enum" => read_enum(source, items, at, out),
            TokenKind::Keyword if !PATH_KEYWORDS.contains(&text) => at + 1,
            TokenKind::Ident
            | TokenKind::ShadowedMacro
            | TokenKind::Keyword
            | TokenKind::Meta
            | TokenKind::Literal
            | TokenKind::Group(_) => read_call_chain(source, items, at, out),
            _ => at + 1,
        };
    }
}

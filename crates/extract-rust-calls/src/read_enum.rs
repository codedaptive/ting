//! `read_enum`: an `enum` definition, whose variants' fields are types, not calls.

use super::{read_macro_calls, token_is, RustToken, TokenKind};

/// Reads the `enum` whose keyword is `items[at]` and returns the index past its body. A variant `A(u8)` names no
/// call and its field types are not read; only a discriminant (`A = f()`) is code. Without a body, nothing is read
/// and the index after the keyword is returned.
pub(crate) fn read_enum(
    source: &str,
    items: &[RustToken],
    at: usize,
    out: &mut Vec<(usize, String)>,
) -> usize {
    let Some(body) =
        (at + 1..items.len()).find(|&index| items[index].kind == TokenKind::Group(b'{'))
    else {
        return at + 1;
    };
    for variant in items[body]
        .children
        .split(|token| token_is(source, Some(token), ","))
    {
        if let Some(equals) = variant
            .iter()
            .position(|token| token_is(source, Some(token), "="))
        {
            read_macro_calls(source, &variant[equals + 1..], out);
        }
    }
    body + 1
}

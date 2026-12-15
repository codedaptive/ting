use super::RustToken;
use super::TokenKind;
use super::macro_invocation_at;
use super::token_is;

/// True when `items[at]` is a `[..]` group written right after `#` or `#!`. An attribute names no call:
/// `#[cfg(test)]` is not a call to `cfg`.
pub(crate) fn is_attribute_at(source: &str, items: &[RustToken], at: usize) -> bool {
    let before = |back: usize| at.checked_sub(back).and_then(|index| items.get(index));
    items[at].kind == TokenKind::Group(b'[')
        && (token_is(source, before(1), "#")
            || (token_is(source, before(1), "!") && token_is(source, before(2), "#")))
}

/// Adds to `bodies` the parts of every macro invocation and `macro_rules!` in `items`, at any depth: function
/// bodies, item level, statics. A macro's own token tree is not searched here; reading it handles macros nested in
/// it. Attributes are skipped. Stops when the thread's stack runs low (`::kernel::stack`), whose guard then discards
/// the whole reading.
pub(crate) fn find_macro_bodies<'t>(
    source: &str,
    items: &'t [RustToken],
    bodies: &mut Vec<&'t [RustToken]>,
) {
    if ::kernel::stack::exhausted() {
        return;
    }
    let mut at = 0;
    while at < items.len() {
        if let Some((parts, next)) = macro_invocation_at(source, items, at + 1) {
            bodies.extend(parts);
            at = next;
            continue;
        }
        if matches!(items[at].kind, TokenKind::Group(_)) && !is_attribute_at(source, items, at) {
            find_macro_bodies(source, &items[at].children, bodies);
        }
        at += 1;
    }
}

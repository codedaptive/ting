//! `read_call_chain`: every call in one expression chain, `Foo::new().add(p).build()?.len()`, named as the kernel
//! names each.

use super::{
    extend_receiver, macro_call_name, read_chain_root, read_macro_calls, skip_generic, token_is,
    CallReceiver, RustToken, TokenKind,
};

/// Reads the chain starting at `items[at]`: its head, then each `.field`, `.0`, `.method(..)`, `.method::<T>(..)`,
/// `[index]`, `?` and `.await` after it. Every call goes to `out` at the head's byte, since the kernel places each
/// call of a chain at the chain's start. Arguments and index groups are read too. Returns the index past the chain.
/// When the thread's stack runs low (`::kernel::stack`) it reads nothing and returns the end of `items`; the guard
/// then discards the whole reading.
pub(crate) fn read_call_chain(
    source: &str,
    items: &[RustToken],
    at: usize,
    out: &mut Vec<(usize, String)>,
) -> usize {
    if ::kernel::stack::exhausted() {
        return items.len();
    }
    let head = items[at].start;
    let (mut receiver, mut next) = read_chain_root(source, items, at, out);
    loop {
        let token = items.get(next);
        if let Some(index) = token.filter(|token| token.kind == TokenKind::Group(b'[')) {
            read_macro_calls(source, &index.children, out);
            (receiver, next) = (CallReceiver::Other, next + 1);
        } else if token_is(source, token, "?") {
            (receiver, next) = (CallReceiver::Other, next + 1);
        } else if token_is(source, token, ".") {
            match read_link(source, items, next + 1, head, receiver, out) {
                Some(step) => (receiver, next) = step,
                None => return next,
            }
        } else {
            return next;
        }
    }
}

/// The link after a `.` at `items[link]`: `.await`, a tuple index, a field, or a method call, which goes to `out`
/// at `head` named from `receiver`. The receiver after the link and the index past it; `None` when no link is
/// written there.
fn read_link(
    source: &str,
    items: &[RustToken],
    link: usize,
    head: usize,
    receiver: CallReceiver,
    out: &mut Vec<(usize, String)>,
) -> Option<(CallReceiver, usize)> {
    let token = items.get(link)?;
    let text = &source[token.start..token.end];
    match token.kind {
        TokenKind::Keyword if text == "await" => return Some((CallReceiver::Other, link + 1)),
        TokenKind::Literal => return Some((extend_receiver(receiver, text, false), link + 1)),
        TokenKind::Ident => {}
        _ => return None,
    }
    let mut arguments = link + 1;
    if token_is(source, items.get(arguments), "::")
        && token_is(source, items.get(arguments + 1), "<")
    {
        arguments = skip_generic(source, items, arguments + 1, out);
    }
    let Some(group) = items
        .get(arguments)
        .filter(|token| token.kind == TokenKind::Group(b'('))
    else {
        return Some((extend_receiver(receiver, text, false), arguments));
    };
    if let Some(name) = macro_call_name(&receiver, text) {
        out.push((head, name));
    }
    read_macro_calls(source, &group.children, out);
    Some((extend_receiver(receiver, text, true), arguments + 1))
}

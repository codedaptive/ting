//! `read_chain_root`: the first part of an expression chain, a path, its call, a nested macro, a literal or a group.

use super::{
    is_fn_trait_name, is_path_segment, macro_invocation_at, read_macro_calls, skip_generic,
    token_is, CallReceiver, RustToken, TokenKind,
};

/// Reads the chain head at `items[at]` and what makes it a receiver: a path (turbofish dropped, const blocks in it
/// read, `$crate` read as `crate`, a leading `::` kept as the kernel keeps it) and the call of it, a nested macro, a
/// literal, or a bracket group. Adds the path call, if any, to `out` at the head's byte, unless its name is the `Fn`
/// trait family (`is_fn_trait_name`, by name alone), and reads every group it consumes. Returns the receiver for a
/// method written next, and the index just past the head. When the thread's stack runs low (`::kernel::stack`) it
/// reads nothing and returns the end of `items`; the guard then discards the whole reading.
pub(crate) fn read_chain_root(
    source: &str,
    items: &[RustToken],
    at: usize,
    out: &mut Vec<(usize, String)>,
) -> (CallReceiver, usize) {
    if ::kernel::stack::exhausted() {
        return (CallReceiver::Other, items.len());
    }
    let head = &items[at];
    match head.kind {
        TokenKind::Group(_) => {
            read_macro_calls(source, &head.children, out);
            return (CallReceiver::Other, at + 1);
        }
        TokenKind::Literal => return (CallReceiver::Literal, at + 1),
        _ => {}
    }
    let (path, next) = read_path(source, items, at, out);
    if let Some((parts, after)) = macro_invocation_at(source, items, next) {
        parts
            .into_iter()
            .for_each(|part| read_macro_calls(source, part, out));
        return (CallReceiver::Other, after);
    }
    let Some(arguments) = items
        .get(next)
        .filter(|token| token.kind == TokenKind::Group(b'('))
    else {
        let receiver = match path {
            None => CallReceiver::Metavariable,
            // A plain name or `self`; a longer path (`A::B`) is no receiver the kernel keeps.
            Some(name) if next == at + 1 && (head.kind == TokenKind::Ident || name == "self") => {
                CallReceiver::Root(name)
            }
            Some(_) => CallReceiver::Other,
        };
        return (receiver, next);
    };
    if let Some(name) = path.as_deref().filter(|name| !is_fn_trait_name(name)) {
        out.push((head.start, name.to_string()));
    }
    read_macro_calls(source, &arguments.children, out);
    let receiver = match path {
        Some(name) if name.contains("::") => CallReceiver::PathCall(name),
        Some(_) => CallReceiver::Other,
        None => CallReceiver::Metavariable,
    };
    (receiver, next + 1)
}

/// The path starting at `items[at]` with its turbofish dropped (const blocks in it go to `out`), and the index past
/// it. A leading `::` starts the name (`::std::f`). `None` for a path rooted at a metavariable other than `$crate`,
/// whose callee is unknown until expansion.
fn read_path(
    source: &str,
    items: &[RustToken],
    at: usize,
    out: &mut Vec<(usize, String)>,
) -> (Option<String>, usize) {
    let leading = token_is(source, items.get(at), "::");
    let mut name = if leading {
        Some(String::new())
    } else {
        path_text(source, &items[at]).map(str::to_string)
    };
    let mut next = if leading { at } else { at + 1 };
    while token_is(source, items.get(next), "::") {
        match items.get(next + 1) {
            Some(segment) if token_is(source, Some(segment), "<") => {
                next = skip_generic(source, items, next + 1, out)
            }
            Some(segment) if is_path_segment(source, segment) => {
                if let Some(name) = name.as_mut() {
                    name.push_str("::");
                    name.push_str(&source[segment.start..segment.end]);
                }
                next += 2;
            }
            _ => break,
        }
    }
    (name, next)
}

fn path_text<'s>(source: &'s str, head: &RustToken) -> Option<&'s str> {
    match (&source[head.start..head.end], head.kind) {
        ("$crate", _) => Some("crate"),
        (_, TokenKind::Meta) => None,
        (text, _) => Some(text),
    }
}

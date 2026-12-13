//! `split_ruby_method_ref`: a Ruby member call's receiver and method.

use crate::split_method_ref::split_method_ref;

/// The receiver and method of a Ruby member call's name, and whether it was dotted (fork `matchMethodCall`'s
/// `dotMatch`, name-matcher.ts:24400-24402, its Ruby `^([\w.]+)\.(\w+[!?])$` tried before the shared form):
/// `receiver.method` with a receiver of words and dots and a method of one word ending in `!` or `?`
/// (`writer.flush!`, `options.key?`) is dotted; any other name splits as `split_method_ref` splits it.
pub fn split_ruby_method_ref(name: &str) -> Option<(&str, &str, bool)> {
    let bang_or_predicate = name.rsplit_once('.').filter(|(receiver, method)| {
        !receiver.is_empty()
            && receiver.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
            && method
                .strip_suffix(['!', '?'])
                .is_some_and(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
    });
    match bang_or_predicate {
        Some((receiver, method)) => Some((receiver, method, true)),
        None => split_method_ref(name),
    }
}

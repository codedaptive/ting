//! `split_method_ref`: a member call's receiver and method.

use crate::is_word::is_word;

/// A method part: a word, or Objective-C selector keywords each ending in `:` (`storeImage:`, `setX:y:`).
fn is_method(s: &str) -> bool {
    match s.strip_suffix(':') {
        None => is_word(s),
        Some(keywords) => keywords.split(':').all(is_word),
    }
}

/// The receiver and method of a member call's name, and whether it was dotted (fork `matchMethodCall`'s `dotMatch`
/// and `colonMatch`): `receiver.method` with a receiver of words and dots (`builder.Services.AddCoreServices` splits
/// at its last dot; `self.cache.get`) is dotted; `Class::method` with one word each side is not. `None` for any other
/// shape, a chained call (`Foo().bar`) included. The Lua `a:b` form is split by `split_lua_method_ref`; the fork's JS
/// (`$` in names), C++ (`operator+`) and R (`a$b`) forms come with those languages.
pub fn split_method_ref(name: &str) -> Option<(&str, &str, bool)> {
    if let Some((receiver, method)) = name.rsplit_once('.') {
        let receiver_ok = !receiver.is_empty()
            && receiver
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.');
        if receiver_ok && is_method(method) {
            return Some((receiver, method, true));
        }
    }
    let (class, method) = name.split_once("::")?;
    (is_word(class) && is_word(method)).then_some((class, method, false))
}

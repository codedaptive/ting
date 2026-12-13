use super::CallReceiver;
use super::RustToken;
use super::TokenKind;

/// `self.m()`, `Self::f()`, `super::f()`, `crate::f()`: keywords that read as path segments, not as syntax.
pub(crate) const PATH_KEYWORDS: &[&str] = &["self", "Self", "super", "crate"];

/// True for a name, or for a keyword that reads as a path segment (`self`, `Self`, `super`, `crate`).
pub(crate) fn is_path_segment(source: &str, token: &RustToken) -> bool {
    token.kind == TokenKind::Ident
        || (token.kind == TokenKind::Keyword
            && PATH_KEYWORDS.contains(&&source[token.start..token.end]))
}

/// The trait sugar `Fn(u8) -> u8` and its kin take the shape of a call but name a trait.
const FN_TRAITS: &[&str] = &["Fn", "FnMut", "FnOnce"];
/// The paths std and core give the traits, written with or without a leading `::`. `::core::ops::` is accepted for
/// symmetry with `core::ops::`.
const FN_TRAIT_MODULES: &[&str] = &["std::ops::", "core::ops::", "::std::ops::", "::core::ops::"];

/// True when the call path `name`, as the reader builds it (a leading `::` kept, `$crate` read as `crate`), names
/// `Fn`, `FnMut` or `FnOnce`: one of them bare, or one of them under `FN_TRAIT_MODULES`. The decision is by name
/// alone, whatever is written before or after the path, so the sugar is never a call wherever it
/// stands: `dyn Fn(u8)`, `where F: Fn(u8) + FnOnce()`, `std::ops::Fn(u8)`. Any other path ending in one of them
/// (`custom::Fn`, `ops::Fn`, `crate::Fn`) is a call. Known difference, accepted: a user item
/// literally named `Fn`, `FnMut` or `FnOnce`, called bare inside a macro body, is not extracted, although the kernel
/// names it.
pub(crate) fn is_fn_trait_name(name: &str) -> bool {
    FN_TRAITS.contains(&name)
        || FN_TRAIT_MODULES.iter().any(|module| {
            name.strip_prefix(module)
                .is_some_and(|last| FN_TRAITS.contains(&last))
        })
}

/// The name of `.method(..)` called on `receiver`, as kernel/src/rustlang.rs extract_call writes it: `x.m`,
/// `self.m`, `x.a.b().m`, `Foo::new().m`, else the bare `m`. `None` on a literal, where the kernel emits no call,
/// and on a metavariable, whose receiver is unknown until expansion.
pub(crate) fn macro_call_name(receiver: &CallReceiver, method: &str) -> Option<String> {
    match receiver {
        // The kernel keeps no receiver named like another language's `self` (`this`, `cls`) on a plain name.
        CallReceiver::Root(root) if matches!(root.as_str(), "this" | "cls") => {
            Some(method.to_string())
        }
        CallReceiver::Root(text) | CallReceiver::Chain { text, .. } => {
            Some(format!("{text}.{method}"))
        }
        CallReceiver::PathCall(path) => Some(format!("{path}().{method}")),
        CallReceiver::Other => Some(method.to_string()),
        CallReceiver::Literal | CallReceiver::Metavariable => None,
    }
}

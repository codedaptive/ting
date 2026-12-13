//! `strip_generic_args`: a Pascal type name without its generic parameters.

use std::sync::OnceLock;

use regex::Regex;

fn args_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<[^>]*>").expect("literal regex"))
}

/// The text with each `<...>` run removed (`TList<T>.TEnum` gives `TList.TEnum`) (the fork's
/// `.replace(/<[^>]*>/g, '')`, pascal-scope.ts:315, 707).
pub fn strip_generic_args(text: &str) -> String {
    args_re().replace_all(text, "").into_owned()
}

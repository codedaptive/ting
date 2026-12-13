//! `expand_cpp_macro`: the fork's `expandCppMacro`.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::bytes::Regex;

use super::CppMacro;
use ::source_files::js::js_regex;
use ::source_files::js::js_replace_all;
use ::source_files::js::js_trim_units;

/// The expansion of `cpp_macro` for the arguments `args` (as written): each identifier of the body that names a
/// parameter replaced by its argument, trimmed (a later parameter of the same name wins), then each `a ## b`
/// pasted into one token. None when the arguments don't fit the parameters; one empty argument fits none.
pub(crate) fn expand_cpp_macro(cpp_macro: &CppMacro, args: &[Vec<u16>]) -> Option<Vec<u16>> {
    static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"[A-Za-z_]\w*", ""));
    static PASTE: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\s*##\s*", ""));
    let (Some(word), Some(paste)) = (&*WORD, &*PASTE) else { return None };
    let no_args = cpp_macro.params.is_empty() && args.len() == 1 && js_trim_units(&args[0]).is_empty();
    let values: Vec<&[u16]> = if no_args { Vec::new() } else { args.iter().map(|a| js_trim_units(a)).collect() };
    if values.len() != cpp_macro.params.len() {
        return None;
    }
    let value_of: HashMap<&str, &[u16]> = cpp_macro.params.iter().map(String::as_str).zip(values).collect();
    let replaced = js_replace_all(&cpp_macro.body, word, |w| {
        value_of.get(String::from_utf16_lossy(w).as_str()).map_or_else(|| w.to_vec(), |v| v.to_vec())
    });
    Some(js_replace_all(&replaced, paste, |_| Vec::new()))
}

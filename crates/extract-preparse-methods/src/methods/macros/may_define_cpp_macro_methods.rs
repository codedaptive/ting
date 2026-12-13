//! `may_define_cpp_macro_methods`: the fork's `mayDefineCppMacroMethods`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::index_of;
use ::source_files::js::js_regex;

/// Whether the C++ text (`view`, its `js_view`) may define a method with a macro of its own: a function-like
/// `#define` whose replacement, on any of its lines, writes `::` and a `{`. A cheap test of the raw text, read past
/// nothing (a `#define` in a comment passes it too).
pub(crate) fn may_define_cpp_macro_methods(view: &[u8]) -> bool {
    static CANDIDATE: LazyLock<Option<Regex>> = LazyLock::new(|| {
        js_regex(r"^[ \t]*#[ \t]*define[ \t]+[A-Za-z_]\w*\([^)\n]*\)((?:[^\n]*\\\r?\n)*[^\n]*)", "m")
    });
    if index_of(view, b"define", 0).is_none() {
        return false;
    }
    let Some(candidate) = &*CANDIDATE else { return false };
    candidate.captures_iter(view).any(|m| {
        m.get(1).is_some_and(|r| index_of(r.as_bytes(), b"::", 0).is_some() && r.as_bytes().contains(&b'{'))
    })
}

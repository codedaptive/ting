use ::source_model::js::js_regex;
use ::source_model::js::js_replace_all;
use ::source_model::js::js_view;
use regex::bytes::Regex;
use std::sync::LazyLock;
use super::super::lex::literal_close;

/// `units` with each `/* … */` and then each `//` comment (to the line's end) turned to one space.
pub(crate) fn without_comments(units: &[u16]) -> Vec<u16> {
    static BLOCK: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"/\*[\s\S]*?\*/", ""));
    static LINE: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"//[^\n]*", ""));
    let space = |_: &[u16]| vec![u16::from(b' ')];
    let mut out = units.to_vec();
    for re in [&*BLOCK, &*LINE].into_iter().flatten() {
        out = js_replace_all(&out, re, space);
    }
    out
}

/// A spliced directive's `units` up to the `//` comment that ends it (a `//` in a string or character literal
/// aside); all of them when there is none.
pub(crate) fn without_line_comment(units: &[u16]) -> &[u16] {
    let view = js_view(units);
    let mut i = 0;
    while i < view.len() {
        let c = view[i];
        if c == b'"' || c == b'\'' {
            i = literal_close(&view, i) - 1;
        } else if c == b'/' && view.get(i + 1) == Some(&b'/') {
            return &units[..i];
        }
        i += 1;
    }
    units
}

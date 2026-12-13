//! `blank_cpp_api_prefix_macros`: the fork's `blankCppApiPrefixMacros`.

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank an export or visibility macro in front of a member or method declaration (`ENGINE_API virtual void
/// Tick(…)`, `static ENGINE_API void Add(…)`): an ALL-CAPS word ending `_API`, `_EXPORT` or `_ABI`, followed by
/// whitespace and a declaration token. A value use (`x = SOME_API;`, `== FOO_API)`) is followed by something else
/// and stays. Equal-length spaces. C++ only.
pub(crate) fn blank_cpp_api_prefix_macros(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let mut at = 0;
    while at < view.len() {
        if !is_word(view[at]) || (at > 0 && is_word(view[at - 1])) {
            at += 1;
            continue;
        }
        let end = word_end(&view, at);
        let word = &view[at..end];
        let caps = word[0].is_ascii_uppercase()
            && word.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        let suffix = [&b"_API"[..], b"_EXPORT", b"_ABI"].iter().any(|s| word.len() > s.len() && word.ends_with(s));
        let next = end + view[end..].iter().take_while(|&&b| is_js_space(b)).count();
        let declaration = next > end && view.get(next).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_');
        if caps && suffix && declaration {
            out[at..end].fill(u16::from(b' '));
        }
        at = end;
    }
    out
}

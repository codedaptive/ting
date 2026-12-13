//! `js_keyword_sites`: where JS/TS declarations of a kind can start.

use crate::is_js_regex_word_at::is_js_regex_word_at;
use resolve_framework_object_literal::skip_js_space;

/// Each `\b(?:keyword)\s` in `text` (fork `VAR_DECL_SITE`, `FN_DECL_SITE`, `name-matcher.ts:13994-13995`): the
/// keyword's offset and the offset past the whitespace after it.
pub(crate) fn js_keyword_sites<'a>(text: &'a str, keywords: &'a [&str]) -> impl Iterator<Item = (usize, usize)> + 'a {
    let b = text.as_bytes();
    (0..b.len()).filter_map(move |at| {
        if at > 0 && is_js_regex_word_at(b, at - 1) {
            return None;
        }
        let kw = keywords.iter().find(|kw| b[at..].starts_with(kw.as_bytes()))?;
        let after = skip_js_space(text, at + kw.len());
        (after > at + kw.len()).then_some((at, after))
    })
}

//! `include_refids`: the fork's `<include refid="…">` loop in `MyBatisExtractor.extractMapper`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::js_view;

/// The fork's `/<include\b[^>]*\brefid\s*=\s*(["'])([^"']+)\1/g`, the backreference written out as two quote
/// alternatives (the value excludes both quotes, so they match the same).
static INCLUDE: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r#"<include\b[^>]*\brefid\s*=\s*(?:"([^"']+)"|'([^"']+)')"#, ""));

/// Each `<include … refid="…">` in `body` (a statement's body, UTF-16 units), in order: the offset of its `<` in
/// `body`, and the refid. Matches do not overlap; with several `refid`s in one tag the last one counts, as the
/// greedy `[^>]*` reaches it first.
pub(crate) fn include_refids(body: &[u16]) -> Vec<(usize, String)> {
    let Some(re) = INCLUDE.as_ref() else { return Vec::new() };
    re.captures_iter(&js_view(body))
        .filter_map(|caps| {
            let (whole, value) = (caps.get(0)?, caps.get(1).or_else(|| caps.get(2))?);
            Some((whole.start(), String::from_utf16_lossy(&body[value.start()..value.end()])))
        })
        .collect()
}

//! `cpp_type_text`: the fork's `cppTypeText`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use super::super::lex::matching;
use ::source_files::js::js_regex;
use ::source_files::js::js_trim_units;
use ::source_files::js::js_view;

/// The type a definition's leading text `return_text` writes, without its template header, attributes
/// (`[[nodiscard]]`), specifiers (`inline`, `static`, …) and attribute macros in front (`PROTOBUF_NOINLINE`,
/// `ABSL_MUST_USE_RESULT`, one with its `(…)`), stripped in turn until none is left. Empty for a template header
/// that does not close.
pub(crate) fn cpp_type_text(return_text: &[u16]) -> Vec<u16> {
    static PREFIXES: LazyLock<[Option<Regex>; 3]> = LazyLock::new(|| {
        [
            r"^\[\[[^\]]*\]\]\s*",
            r"^(?:inline|static|virtual|constexpr|consteval|explicit|extern|friend|__forceinline)\b\s*",
            r"^[A-Z][A-Z0-9]*_[A-Z0-9_]*(?:\s*\([^()]*\))?\s+",
        ]
        .map(|p| js_regex(p, ""))
    });
    let mut text = js_trim_units(return_text).to_vec();
    loop {
        let before = text.clone();
        if text.starts_with(&"template".encode_utf16().collect::<Vec<u16>>()) {
            let view = js_view(&text);
            let close = view.iter().position(|&b| b == b'<').and_then(|open| matching(&view, open, b'<', b'>'));
            let Some(close) = close else { return Vec::new() };
            text = js_trim_units(&text[close + 1..]).to_vec();
        }
        for re in PREFIXES.iter().flatten() {
            if let Some(m) = re.find(&js_view(&text)) {
                text = text[m.end()..].to_vec();
            }
        }
        if text == before {
            return text;
        }
    }
}

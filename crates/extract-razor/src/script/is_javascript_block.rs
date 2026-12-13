//! `is_javascript_block`: the fork's `isJavaScriptBlock` in `src/extraction/razor-script.ts`.

use ::source_files::js::is_js_space;
use ::source_files::js::js_regex;
use regex::bytes::Regex;
use std::sync::LazyLock;

static TYPE: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r#"(?i)\btype\s*=\s*["']([^"']*)["']"#, ""));
static EXECUTABLE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(
        r"^(?:module|(?:text|application)/(?:javascript|ecmascript|typescript|babel|jsx)|text/(?:x-)?(?:babel|jsx))$",
        "",
    )
});

/// Whether attributes (`js_view`) lack a matched quoted `type`, or its trimmed value is empty or an accepted
/// executable JavaScript-family type.
pub(crate) fn is_javascript_block(attrs: &[u8]) -> bool {
    let Some(caps) = TYPE.as_ref().and_then(|re| re.captures(attrs)) else {
        return true;
    };
    let Some(value) = caps.get(1) else {
        return true;
    };
    let value = value.as_bytes();
    let start = value
        .iter()
        .position(|&c| !is_js_space(c))
        .unwrap_or(value.len());
    let end = value
        .iter()
        .rposition(|&c| !is_js_space(c))
        .map_or(start, |at| at + 1);
    let value = value[start..end].to_ascii_lowercase();
    value.is_empty() || EXECUTABLE.as_ref().is_some_and(|re| re.is_match(&value))
}

//! `options_object_start`: the fork's `optionsObjectStart` (`src/extraction/vue-options-api.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;

/// The fork's pattern with its `(['"])[^'"]*\1` written as two alternatives: the name between the quotes holds
/// neither quote, so the closing quote is the opening one either way.
static DEFAULT_EXPORT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(
        r#"\bexport\s+default\s+(?:(?:defineComponent|defineNuxtComponent|Vue\s*\.\s*extend)\s*\(\s*|Vue\s*\.\s*component\s*\(\s*(?:'[^'"]*'|"[^'"]*")\s*,\s*)?\{"#,
        "",
    )
});

/// The offset of the `{` of the options object that the script `s` (a `js_view`) default-exports: written there,
/// or passed to `defineComponent`, `defineNuxtComponent`, `Vue.extend` or `Vue.component('name', …)`. The first
/// such export counts; None without one.
pub(crate) fn options_object_start(s: &[u8]) -> Option<usize> {
    DEFAULT_EXPORT.as_ref()?.find(s).map(|m| m.end() - 1)
}

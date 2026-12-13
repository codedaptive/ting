//! `is_module_script`: the fork's module-script test in `SvelteExtractor.extractScriptBlocks`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::is_js_space;
use ::source_files::js::js_regex;

static CONTEXT_MODULE: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r#"context\s*=\s*["']module["']"#, ""));

/// Whether a `<script>` tag's `attrs` (a `js_view`) make it a module script: Svelte 4's `context="module"`, or
/// Svelte 5's bare `module` attribute. The fork's `/(?:^|\s)module(?=[\s=]|$)/` half has a lookahead, so it is
/// checked by hand: `module` at the start or after a space, followed by a space, `=` or the end.
pub(crate) fn is_module_script(attrs: &[u8]) -> bool {
    if CONTEXT_MODULE.as_ref().is_some_and(|re| re.is_match(attrs)) {
        return true;
    }
    const WORD: &[u8] = b"module";
    (0..attrs.len()).any(|at| {
        attrs[at..].starts_with(WORD)
            && (at == 0 || is_js_space(attrs[at - 1]))
            && attrs.get(at + WORD.len()).is_none_or(|&b| is_js_space(b) || b == b'=')
    })
}

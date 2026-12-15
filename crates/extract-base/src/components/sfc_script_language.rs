//! `sfc_script_language`: the fork's `sfcScriptLanguage` (`src/extraction/sfc-script.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::shared_model::Language;

static TS_LANG_ATTR: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r#"lang\s*=\s*["'](ts|typescript)["']"#, ""));
static TSX_LANG_ATTR: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r#"lang\s*=\s*["']tsx["']"#, ""));

/// The language a `<script>` block of a `host` component is read with, from its opening tag's `attrs` (a `js_view`):
/// `lang="ts"` or `lang="typescript"` is TypeScript; `lang="tsx"` is TSX in a Vue component only (Svelte has no TSX
/// scripts); anything else is JavaScript, whose grammar reads JSX already.
pub fn sfc_script_language(attrs: &[u8], host: Language) -> Language {
    let matches = |re: &LazyLock<Option<Regex>>| re.as_ref().is_some_and(|re| re.is_match(attrs));
    if matches(&TS_LANG_ATTR) {
        return Language::Typescript;
    }
    if host == Language::Vue && matches(&TSX_LANG_ATTR) {
        return Language::Tsx;
    }
    Language::Javascript
}

//! `is_jsx_child_language`: the fork's `JSX_CHILD_LANGUAGES` (4fdda779 callback-synthesizer.ts:2036-2042).

use ::shared_model::Language;

use crate::is_js_family::is_js_family;

/// The JS family, Vue and Svelte: a tie between same-named candidates goes to one of these.
pub fn is_jsx_child_language(language: Language) -> bool {
    is_js_family(language) || matches!(language, Language::Vue | Language::Svelte)
}

//! `is_js_super_call_language`: the languages whose `super` calls are read where each call starts.

use ::shared::Language;

/// TypeScript, TSX, JavaScript and JSX (fork `SUPER_CALL_LANGUAGES` and `isJsSuperCallLanguage`,
/// `js-super-calls.ts:21`, `:26-29`): the languages `is_js_super_call_site` reads, and whose classes a `super` call's
/// ancestry walk climbs through.
pub(crate) fn is_js_super_call_language(language: Language) -> bool {
    matches!(language, Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx)
}

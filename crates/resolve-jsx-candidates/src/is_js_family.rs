//! `is_js_family`: the fork's `JS_FAMILY` (4fdda779 callback-synthesizer.ts:64).

use ::shared_model::Language;

/// TypeScript, JavaScript, TSX and JSX.
pub fn is_js_family(language: Language) -> bool {
    matches!(
        language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    )
}

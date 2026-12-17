//! `is_jsx_family`: the fork's `JSX_FAMILY` (4fdda779 callback-synthesizer.ts:65-66).

use ::shared_model::Language;

/// The languages that can write JSX: not TypeScript's `.ts` files.
pub fn is_jsx_family(language: Language) -> bool {
    matches!(language, Language::Tsx | Language::Jsx | Language::Javascript)
}

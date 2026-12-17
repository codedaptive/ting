//! `is_esm_language`: the languages whose imports are ES module specifiers.

use ::shared_model::Language;

/// TypeScript, TSX, JavaScript, JSX, ArkTS and the single-file components that script in them (fork
/// `ESM_IMPORT_LANGUAGES`).
pub fn is_esm_language(language: Language) -> bool {
    matches!(
        language,
        Language::Typescript
            | Language::Tsx
            | Language::Javascript
            | Language::Jsx
            | Language::Arkts
            | Language::Svelte
            | Language::Vue
            | Language::Astro
    )
}

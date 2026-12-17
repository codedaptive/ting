//! `is_object_literal_language`: the languages whose object literals declare callable members (fork
//! name-matcher.ts:15396).

use ::shared_model::Language;

/// TypeScript, TSX, JavaScript, JSX, ArkTS and the script blocks of Vue, Svelte and Astro components (fork
/// `OBJECT_LITERAL_LANGUAGES`, name-matcher.ts:15391-15396): their object literals declare callable members used as a
/// namespace (`export const api = { call() {…} }`).
pub fn is_object_literal_language(language: Language) -> bool {
    matches!(
        language,
        Language::Typescript
            | Language::Tsx
            | Language::Javascript
            | Language::Jsx
            | Language::Arkts
            | Language::Vue
            | Language::Svelte
            | Language::Astro
    )
}

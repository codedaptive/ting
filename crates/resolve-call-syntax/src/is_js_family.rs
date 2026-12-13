//! `is_js_family`: the languages whose calls are JS/TS calls.

use shared_model::Language;

/// TypeScript, TSX, JavaScript, JSX and the Vue, Svelte and Astro components that script in them (fork `JS_FAMILY`,
/// `name-matcher.ts:4298`): a bare `t('key')` in a `.vue` file reads as it does in a `.ts` one.
pub fn is_js_family(language: Language) -> bool {
    matches!(
        language,
        Language::Typescript
            | Language::Tsx
            | Language::Javascript
            | Language::Jsx
            | Language::Vue
            | Language::Svelte
            | Language::Astro
    )
}

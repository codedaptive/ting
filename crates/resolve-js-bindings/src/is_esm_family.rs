//! `is_esm_family`: the languages whose module boundary is `import`/`export`.

use shared_model::Language;

/// Fork `ESM_FAMILY` (`name-matcher.ts:1921`): TypeScript, TSX, JavaScript, JSX and ArkTS, whose module boundary is
/// `import`/`export` (or CommonJS). Single-file components are not in it.
pub fn is_esm_family(language: Language) -> bool {
    matches!(language, Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Arkts)
}

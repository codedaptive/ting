//! The TypeScript walker configuration, fork 4fdda779 languages/typescript.ts:185-307. Stateless apart from the
//! language it reports; each file gets its own walker context.

use ::shared::Language;

/// `language` is `Typescript`, `Tsx` or `Arkts`: `Tsx` picks the TSX grammar and the others TypeScript's, and it is the
/// language the walker stamps on nodes. ArkTS's extractor (crate `extract-arkts`) holds one stamped `Arkts` and
/// brings its own grammar.
pub struct TypeScriptExtractor {
    pub language: Language,
}

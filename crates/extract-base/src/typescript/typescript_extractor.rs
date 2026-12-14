//! The TypeScript walker configuration, fork 4fdda779 languages/typescript.ts:185-307. Stateless apart from the
//! language it reports; each file gets its own walker context.

use ::shared_model::Language;

/// TSX selects the JSX-capable grammar. Other supplied language stamps use TypeScript.
pub struct TypeScriptExtractor {
    pub language: Language,
}

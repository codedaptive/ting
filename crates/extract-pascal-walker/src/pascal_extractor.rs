//! `PascalExtractor`: the fork's `pascalExtractor` (`src/extraction/languages/pascal.ts`) for the native walker.

/// Pascal and Delphi source for `extract_tree_sitter`: its mappings (`LanguageExtractor`), its pre-parse
/// (`LanguageHooks`) and its symbol metadata (`MetadataHooks`). It holds no state.
#[derive(Debug, Default, Clone, Copy)]
pub struct PascalExtractor;

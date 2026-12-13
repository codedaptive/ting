//! The Luau walker configuration, fork 4fdda779 languages/luau.ts:16-36 (`luauExtractor`): Lua's, plus type aliases,
//! `export type` and typed signatures. Stateless; each file gets its own walker context.

/// Luau's tree-sitter walker: its grammar mappings, hooks and metadata are in luau_language.rs, luau_hooks.rs and
/// luau_metadata.rs.
#[derive(Default)]
pub struct LuauExtractor;

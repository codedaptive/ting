//! The Luau walker configuration, fork 4fdda779 languages/luau.ts:16-36 (`luauExtractor`): Lua's, plus type aliases,
//! `export type` and typed signatures. Stateless; each file gets its own walker context.

/// Luau shares Lua's receiver and import hooks and reads its own typed signatures.
#[derive(Default)]
pub struct LuauExtractor;

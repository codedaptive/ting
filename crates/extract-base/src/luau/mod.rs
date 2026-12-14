//! Luau's walker mappings, hooks and metadata, from languages/luau.ts at 4fdda779: Lua's hooks, with Luau's own
//! signature and `export type` reading.

mod luau_extractor;
mod luau_is_exported;
mod luau_language;
mod luau_metadata;

pub use luau_extractor::LuauExtractor;

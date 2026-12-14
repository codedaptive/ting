//! Luau grammar mappings, fork 4fdda779 languages/luau.ts:17-20: Lua's (languages/lua.ts:69-84) plus
//! `type X = ...` and `export type X = ...` as type aliases.

use super::LuauExtractor;
use crate::lua::{LuaExtractor, CALLS, FUNCTIONS, VARIABLES};
use ::shared_model::Language;
use crate::context::{LanguageExtractor, LanguageHooks, MetadataHooks};

impl LanguageExtractor for LuauExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("luau").unwrap_or_else(|| panic!("luau grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Luau
    }
    fn function_types(&self) -> &'static [&'static str] {
        FUNCTIONS
    }
    fn call_types(&self) -> &'static [&'static str] {
        CALLS
    }
    fn variable_types(&self) -> &'static [&'static str] {
        VARIABLES
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_definition"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        &LuaExtractor
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

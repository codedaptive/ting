//! Lua grammar mappings, fork 4fdda779 languages/lua.ts:69-84. Lua has no classes, interfaces, enums or import
//! statements: tables stand for all of them, and `require` is a call (lua_visit_node.rs).

use super::LuaExtractor;
use ::shared::Language;
use extract_base_context::{LanguageExtractor, LanguageHooks, MetadataHooks};

impl LanguageExtractor for LuaExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("lua").unwrap_or_else(|| panic!("lua grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Lua
    }
    // Global, table (`function t.f`), method (`function t:m`) and `local function` forms; an anonymous
    // `function() ... end` is captured through the variable it is assigned to.
    fn function_types(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["function_call"]
    }
    // A top-level `M.run = function() ... end` introduces a module member as a declaration does.
    fn variable_types(&self) -> &'static [&'static str] {
        &["variable_declaration", "assignment_statement"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

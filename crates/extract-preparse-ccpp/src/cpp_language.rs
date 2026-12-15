//! C++ grammar mappings from the fork's `cppExtractor` (c-cpp.ts:2972-3093 at 4fdda779).

use super::CppExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared_model::Language;

impl LanguageExtractor for CppExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("cpp").unwrap_or_else(|| panic!("C++ grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Cpp
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_definition"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_specifier"]
    }
    /// `field_declaration` covers pure-virtual methods, which have no body; `classify_method_in` keeps data members
    /// and prototypes on the children walk.
    fn method_types(&self) -> &'static [&'static str] {
        &["function_definition", "field_declaration"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_specifier"]
    }
    fn union_types(&self) -> &'static [&'static str] {
        &["union_specifier"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_specifier"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enumerator"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_definition", "alias_declaration"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["preproc_include"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["declaration"]
    }
    fn name_field(&self) -> &'static str {
        "declarator"
    }
    /// A bodiless `class Foo;` is a forward declaration or an elaborated type, never a definition.
    fn options(&self) -> WalkerOptions {
        WalkerOptions { skip_bodiless_class: true, ..WalkerOptions::default() }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

//! C grammar mappings from the fork's `cExtractor` (c-cpp.ts:565-629 at 4fdda779). C has no classes or methods.

use super::CExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks};
use ::shared_model::Language;

impl LanguageExtractor for CExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("c").unwrap_or_else(|| panic!("C grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::C
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_definition"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_specifier"]
    }
    /// A bodiless `union U;` is a forward declaration, skipped as a bodiless struct is.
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
        &["type_definition"]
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
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

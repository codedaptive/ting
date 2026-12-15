//! The vendored VB.NET grammar and VB.NET's declaration mappings (languages/vbnet.ts:46-84).
//! Holds an `unsafe` block: `grammar()` calls the vendored C entry point `kernel_grammars::tree_sitter_vbnet`
//! through FFI (`LanguageFn::from_raw`), which Rust cannot check.

use super::VbnetExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks};
use ::shared_model::Language;

impl LanguageExtractor for VbnetExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        // SAFETY: `tree_sitter_vbnet` is the C entry point of the grammar kernel-grammars compiles and links; it
        // takes no arguments and returns the static `TSLanguage` its generated parser defines.
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_vbnet) }.into()
    }
    fn language(&self) -> Language {
        Language::Vbnet
    }
    /// VB Modules are static containers (Shared members, no instantiation), indexed as classes so their members get
    /// normal containment and qualification.
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration", "module_declaration"]
    }
    /// P/Invoke `Declare Function`, interface members (their own node types in this grammar) and body-less
    /// `MustOverride` members are methods too.
    fn method_types(&self) -> &'static [&'static str] {
        &[
            "method_declaration",
            "constructor_declaration",
            "external_method_declaration",
            "interface_method_declaration",
            "abstract_method_declaration",
        ]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["interface_declaration"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["structure_declaration"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_declaration"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enum_member_declaration"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["delegate_declaration"]
    }
    fn package_types(&self) -> &'static [&'static str] {
        &["namespace_declaration"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["imports_statement"]
    }
    /// VB uses parentheses for both calls and indexing, which the grammar splits only by heuristic; all three
    /// shapes are call sites (the `extract_call` hook names them).
    fn call_types(&self) -> &'static [&'static str] {
        &["invocation_expression", "array_access_expression", "generic_invocation_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["declaration_statement"]
    }
    fn field_types(&self) -> &'static [&'static str] {
        &["field_declaration"]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &["property_declaration", "interface_property_declaration", "abstract_property_declaration"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

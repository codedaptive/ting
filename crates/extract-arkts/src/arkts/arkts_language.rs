//! ArkTS uses the shared TypeScript declaration kinds and adds UI structs and calls.
//!
//! `unsafe`: the grammar is the vendored C build in `kernel-grammars` (tree-sitter-arkts 0.2.0, ABI 14), reached
//! only through its raw `extern "C"` language function, which `LanguageFn::from_raw` requires to be wrapped in
//! `unsafe`; the kernel loads its vendored grammars the same way (kernel/src/langs.rs).

use super::ArktsExtractor;
use extract_base::typescript::kinds;
use extract_base_context::{LanguageExtractor, LanguageHooks, MetadataHooks};
use ::shared_model::Language;

impl LanguageExtractor for ArktsExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_arkts) }.into()
    }
    fn language(&self) -> Language {
        Language::Arkts
    }
    /// `@Component struct X { … }`: a struct whose members extract as class members (arkts.ts:105).
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_declaration"]
    }
    /// build()-DSL component instantiations and detached attribute chains are call sites (arkts.ts:116).
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression", "arkui_component_expression", "leading_dot_expression"]
    }
    fn function_types(&self) -> &'static [&'static str] {
        kinds::FUNCTION
    }
    fn class_types(&self) -> &'static [&'static str] {
        kinds::CLASS
    }
    fn method_types(&self) -> &'static [&'static str] {
        kinds::METHOD
    }
    fn interface_types(&self) -> &'static [&'static str] {
        kinds::INTERFACE
    }
    fn enum_types(&self) -> &'static [&'static str] {
        kinds::ENUM
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        kinds::ENUM_MEMBER
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        kinds::TYPE_ALIAS
    }
    fn property_types(&self) -> &'static [&'static str] {
        kinds::PROPERTY
    }
    fn variable_types(&self) -> &'static [&'static str] {
        kinds::VARIABLE
    }
    fn import_types(&self) -> &'static [&'static str] {
        kinds::IMPORT
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

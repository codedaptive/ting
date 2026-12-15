//! Solidity's declaration mappings (fork 4fdda779 src/extraction/languages/solidity.ts:57-84).
//!
//! `unsafe`: the grammar is the vendored C build in `kernel-grammars` (tree-sitter-solidity b239a95, ABI 14), reached
//! only through its raw `extern "C"` language function, which `LanguageFn::from_raw` requires to be wrapped in
//! `unsafe`; the kernel loads its vendored grammars the same way (kernel/src/langs.rs).

use super::SolidityExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared_model::Language;

impl LanguageExtractor for SolidityExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_solidity) }.into()
    }
    fn language(&self) -> Language {
        Language::Solidity
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_definition", "modifier_definition"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["contract_declaration", "library_declaration"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &[
            "function_definition",
            "modifier_definition",
            "constructor_definition",
            "fallback_receive_definition",
        ]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["interface_declaration"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_declaration"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_declaration"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["user_defined_type_definition"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_directive"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression", "emit_statement", "revert_statement", "modifier_invocation"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["state_variable_declaration", "constant_variable_declaration"]
    }
    fn field_types(&self) -> &'static [&'static str] {
        &["state_variable_declaration", "struct_member"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

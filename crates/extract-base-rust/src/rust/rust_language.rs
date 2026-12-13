//! Rust's declaration mappings include bodiless trait methods and unit structs.

use super::RustExtractor;
use ::shared::{Language, NodeKind};
use extract_base_context::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};

impl LanguageExtractor for RustExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("rust").unwrap_or_else(|| panic!("Rust grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Rust
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_item", "function_signature_item"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["function_item", "function_signature_item"]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["trait_item"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_item"]
    }
    fn union_types(&self) -> &'static [&'static str] {
        &["union_item"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_item"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enum_variant"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_item"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["use_declaration"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["let_declaration", "const_item", "static_item"]
    }
    fn options(&self) -> WalkerOptions {
        WalkerOptions {
            allow_bodiless_struct: true,
            interface_kind: Some(NodeKind::Trait),
            ..Default::default()
        }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

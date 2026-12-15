//! Objective-C grammar mappings from the fork's `objcExtractor` (`languages/objc.ts` at 4fdda779). Only
//! `@interface` mints a class; `@implementation` reuses it through `visit_node`. A protocol is a `Protocol`.

use super::ObjcExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared_model::{Language, NodeKind};

impl LanguageExtractor for ObjcExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        crate::names::objc_grammar()
    }
    fn language(&self) -> Language {
        Language::Objc
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_definition"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_interface"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["method_definition"]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["protocol_declaration"]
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
        &["type_definition"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["preproc_include"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression", "message_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["declaration"]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &["property_declaration"]
    }
    fn name_field(&self) -> &'static str {
        "declarator"
    }
    /// The fork's `interfaceKind: 'protocol'`.
    fn options(&self) -> WalkerOptions {
        WalkerOptions { interface_kind: Some(NodeKind::Protocol), ..WalkerOptions::default() }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

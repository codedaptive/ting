//! Pascal's mappings, as `pascal.ts` sets them; its name and body fields are the trait defaults (`name`, `body`).

use super::{pascal_grammar, PascalExtractor};
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared_model::Language;

impl LanguageExtractor for PascalExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        pascal_grammar()
    }
    fn language(&self) -> Language {
        Language::Pascal
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["declProc"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["declClass"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["declProc"]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["declIntf"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["declEnum"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["declType"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["declUses"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["exprCall"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["declField", "declConst"]
    }
    fn params_field(&self) -> &'static str {
        "args"
    }
    fn return_field(&self) -> &'static str {
        "type"
    }
    /// Signatures read the source as written, so a Delphi attribute the pre-parse blanked still shows in them.
    fn options(&self) -> WalkerOptions {
        WalkerOptions { signature_as_written: true, ..WalkerOptions::default() }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

use extract_base_context::{LanguageExtractor, WalkerOptions};
use shared_model::Language;

pub struct PascalTestExtractor;

impl LanguageExtractor for PascalTestExtractor {
    fn grammar(&self) -> tree_sitter::Language {
        tree_sitter_pascal::LANGUAGE.into()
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
    fn options(&self) -> WalkerOptions {
        WalkerOptions {
            signature_as_written: true,
            ..WalkerOptions::default()
        }
    }
}

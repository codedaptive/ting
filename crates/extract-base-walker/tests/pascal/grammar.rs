use super::{extract_tree_sitter, ExtractionResult, Language, LanguageExtractor, WalkerOptions};
pub(super) struct PascalTestExtractor;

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

pub(super) fn extract(source: &str) -> ExtractionResult {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_pascal::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(
        !tree.root_node().has_error(),
        "fixture must parse cleanly: {}",
        tree.root_node().to_sexp()
    );
    extract_tree_sitter("Test.pas", source, &PascalTestExtractor)
}

//! Only Erlang's native grammar is registered; the generic walker owns parsing and traversal.

use super::ErlangExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared::Language;

impl LanguageExtractor for ErlangExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        tree_sitter_erlang::LANGUAGE.into()
    }
    fn language(&self) -> Language {
        Language::Erlang
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["fun_decl"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["record_decl"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_alias", "opaque"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_attribute", "pp_include", "pp_include_lib"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &[
            "call",
            "internal_fun",
            "external_fun",
            "record_expr",
            "record_update_expr",
            "record_index_expr",
            "record_field_expr",
            "macro_call_expr",
        ]
    }
    fn package_types(&self) -> &'static [&'static str] {
        &["module_attribute"]
    }
    fn params_field(&self) -> &'static str {
        "args"
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}

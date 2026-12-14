//! Python grammar mappings, fork 4fdda779 languages/python.ts:4-18. The name, body, parameters and return-type
//! fields are the trait's defaults, as in the fork.

use super::PythonExtractor;
use ::shared_model::Language;
use crate::context::{LanguageExtractor, LanguageHooks, MetadataHooks};

impl LanguageExtractor for PythonExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("python").unwrap_or_else(|| panic!("python grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Python
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_definition"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_definition"]
    }
    // A function_definition inside a class is a method.
    fn method_types(&self) -> &'static [&'static str] {
        &["function_definition"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_statement", "import_from_statement"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call"]
    }
    // Python declares a variable by assigning it.
    fn variable_types(&self) -> &'static [&'static str] {
        &["assignment"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

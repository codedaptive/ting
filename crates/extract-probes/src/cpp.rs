use extract_base_context::LanguageExtractor;
use shared_model::Language;

pub struct Cpp;

impl LanguageExtractor for Cpp {
    fn language(&self) -> Language {
        Language::Cpp
    }
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("cpp").unwrap()
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_specifier"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_specifier"]
    }
}

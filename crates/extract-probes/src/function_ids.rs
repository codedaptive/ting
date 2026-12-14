use extract_base_context::LanguageExtractor;
use shared_model::Language;

pub struct RustFunctions;

impl LanguageExtractor for RustFunctions {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("rust").unwrap()
    }
    fn language(&self) -> Language {
        Language::Rust
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_item"]
    }
}

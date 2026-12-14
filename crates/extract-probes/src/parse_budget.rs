use extract_base_context::LanguageExtractor;
use shared_model::Language;

pub struct Tsx;

impl LanguageExtractor for Tsx {
    fn grammar(&self) -> tree_sitter::Language {
        ::kernel::langs::grammar_for("tsx").unwrap()
    }

    fn language(&self) -> Language {
        Language::Tsx
    }
}

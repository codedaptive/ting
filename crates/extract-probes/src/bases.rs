use extract_base_context::LanguageExtractor;
use shared_model::Language;

pub struct Classes(pub Language);

impl LanguageExtractor for Classes {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for(self.0.as_str()).unwrap()
    }
    fn language(&self) -> Language {
        self.0
    }
    fn class_types(&self) -> &'static [&'static str] {
        match self.0 {
            Language::Python => &["class_definition"],
            Language::Csharp => &["class_declaration"],
            _ => unreachable!(),
        }
    }
}

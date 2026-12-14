use extract_base_context::LanguageExtractor;
use shared_model::Language;

pub struct Members(pub Language);

impl LanguageExtractor for Members {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for(self.0.as_str()).unwrap()
    }
    fn language(&self) -> Language {
        self.0
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration"]
    }
    fn field_types(&self) -> &'static [&'static str] {
        if self.0 == Language::Php {
            &["property_declaration"]
        } else {
            &["field_declaration"]
        }
    }
    fn property_types(&self) -> &'static [&'static str] {
        if self.0 == Language::Php {
            &[]
        } else {
            &["property_declaration"]
        }
    }
}

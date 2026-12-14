use extract_base_context::{LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use shared_model::Language;
use tree_sitter::Node;

pub struct Namespaces(pub Language);

impl LanguageExtractor for Namespaces {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for(self.0.as_str()).unwrap()
    }
    fn language(&self) -> Language {
        self.0
    }
    fn class_types(&self) -> &'static [&'static str] {
        match self.0 {
            Language::Csharp => &["class_declaration"],
            Language::Cpp => &["class_specifier"],
            _ => unreachable!(),
        }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}

impl LanguageHooks for Namespaces {
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("name").map(|name| source.node_text(name).to_owned())
    }
}

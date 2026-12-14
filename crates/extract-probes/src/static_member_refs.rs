use extract_base_context::{ExtractorContext, LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use shared_model::Language;
use tree_sitter::Node;

pub struct Probe {
    pub language: Language,
    pub self_type: Option<&'static str>,
}

impl LanguageExtractor for Probe {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for(self.language.as_str()).unwrap()
    }
    fn language(&self) -> Language {
        self.language
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn call_types(&self) -> &'static [&'static str] {
        match self.language {
            Language::Java => &["method_invocation"],
            Language::Csharp => &["invocation_expression"],
            Language::Php => &["function_call_expression"],
            Language::Dart => &[],
            _ => &["call_expression"],
        }
    }
}

impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        ctx.visit_function_body(node, "");
        true
    }
    fn receiver_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        self.self_type.map(String::from)
    }
}

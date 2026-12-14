use extract_base_context::{ExtractorContext, ImportHookOutcome, ImportInfo, LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use shared_model::Language;
use tree_sitter::Node;

pub struct Imports(pub Language);

impl LanguageExtractor for Imports {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for(self.0.as_str()).unwrap()
    }
    fn language(&self) -> Language {
        self.0
    }
    fn import_types(&self) -> &'static [&'static str] {
        match self.0 {
            Language::Python => &["import_statement", "import_from_statement"],
            Language::Rust => &["use_declaration"],
            // The walker dispatches re-exports separately.
            Language::Typescript => &["import_statement"],
            _ => unreachable!(),
        }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}

impl LanguageHooks for Imports {
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _: &mut ExtractorContext) -> ImportHookOutcome {
        let (module_name, handled_refs) = match node.kind() {
            "use_declaration" => return ImportHookOutcome::Declined,
            "import_from_statement" => (source.node_text(node.child_by_field_name("module_name").unwrap()), true),
            "import_statement" if self.0 == Language::Python => return ImportHookOutcome::Absent,
            _ => (
                source
                    .node_text(node.child_by_field_name("source").unwrap())
                    .trim_matches('\''),
                false,
            ),
        };
        ImportHookOutcome::Handled(ImportInfo {
            module_name: module_name.into(),
            signature: source.node_text(node).into(),
            handled_refs,
        })
    }
}

use extract_base_context::{ExtractorContext, ImportHookOutcome, ImportInfo, LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use extract_base_walker::extract_tree_sitter;
use shared::{EdgeKind, ExtractionResult, Language, NodeKind, ReferenceKind};
use tree_sitter::Node;

struct Imports(Language);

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
            "import_from_statement" => ("pkg", true),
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

fn extract(path: &str, source: &str, language: Language) -> ExtractionResult {
    let native = Imports(language);
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).unwrap();
    assert!(!parser.parse(source, None).unwrap().root_node().has_error(), "{source}");
    extract_tree_sitter(path, source, &native)
}

fn import_refs(result: &ExtractionResult) -> Vec<(&str, &str)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str()))
        .collect()
}

#[test]
fn recovery_u3_python_wildcard_from_import_links_no_name() {
    let result = extract("src/test.py", "from pkg import *\n", Language::Python);
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(result.nodes[1].kind, NodeKind::Import);
    assert!(import_refs(&result).is_empty());
}

#[test]
fn recovery_u3_python_import_statement_links_each_dotted_module_in_order() {
    let result = extract("src/test.py", "import os.path, sys as s\n", Language::Python);
    assert_eq!(
        import_refs(&result),
        [("file:src/test.py", "os.path"), ("file:src/test.py", "sys")]
    );
}

#[test]
fn recovery_u3_declined_import_hook_creates_no_import_node() {
    let result = extract("src/test.rs", "use module::Item;", Language::Rust);
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].kind, NodeKind::File);
}

#[test]
fn a_side_effect_import_keeps_only_its_module_reference() {
    let result = extract("src/test.ts", "import './x';", Language::Typescript);
    assert_eq!(import_refs(&result), [("file:src/test.ts", "./x")]);
}

#[test]
fn recovery_u3_ts_reexport_links_each_named_export_by_its_source_name() {
    let result = extract(
        "src/test.ts",
        "export { A, B as C, default } from './x';\nexport * from './y';\n",
        Language::Typescript,
    );
    let references: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(references, [("./x", 1, 0), ("A", 1, 9), ("B", 1, 12), ("./y", 2, 0)]);
}

use extract_base_context::{LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use extract_base_walker::extract_tree_sitter;
use shared::{ExtractionResult, Language, NodeKind};
use tree_sitter::Node;

struct Namespaces(Language);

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

fn extract(path: &str, source: &str, language: Language) -> ExtractionResult {
    let native = Namespaces(language);
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).unwrap();
    assert!(!parser.parse(source, None).unwrap().root_node().has_error(), "{source}");
    extract_tree_sitter(path, source, &native)
}

fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    result
        .nodes
        .iter()
        .find(|n| n.name == name)
        .map(|n| n.qualified_name.as_str())
}

#[test]
fn an_inner_csharp_namespace_replaces_the_outer_until_it_closes() {
    let result = extract(
        "src/test.cs",
        "namespace A { namespace B { class X {} } class Y {} }",
        Language::Csharp,
    );
    let kinds: Vec<_> = result.nodes.iter().filter(|n| n.name == "A.B").map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::Namespace]);
    assert_eq!(qualified(&result, "X"), Some("A.B::X"));
    assert_eq!(qualified(&result, "Y"), Some("A::Y"));
}

#[test]
fn an_anonymous_cpp_namespace_leaves_its_contents_bare() {
    let result = extract("src/test.cpp", "namespace { class K {}; }", Language::Cpp);
    assert_eq!(qualified(&result, "K"), Some("K"));
}

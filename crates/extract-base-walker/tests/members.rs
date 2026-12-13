use extract_base_context::LanguageExtractor;
use extract_base_positions::{parse_source, ParseEncoding};
use extract_base_walker::extract_tree_sitter;
use shared::{EdgeKind, Language, NodeKind, ReferenceKind};

struct Members(Language);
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

#[test]
fn missing_php_property_name_does_not_swallow_its_sibling() {
    let source = "<?php class C { public int $, $b; }";
    let php = Members(Language::Php);
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&php.grammar()).unwrap();
    let (tree, _) = parse_source(&mut parser, source, ParseEncoding::Utf16).unwrap();
    assert!(tree.root_node().has_error());
    let result = extract_tree_sitter("src/C.php", source, &php);
    assert!(result.nodes.iter().all(|n| !n.name.is_empty()));
    let fields: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Field)
        .map(|n| (n.name.as_str(), n.signature.as_deref()))
        .collect();
    assert_eq!(fields, [("b", Some("int $b"))]);
}

#[test]
fn target_typed_new_belongs_to_its_property() {
    let source = "class C { public Widget W { get; } = new(); }";
    let result = extract_tree_sitter("src/C.cs", source, &Members(Language::Csharp));
    let owner = result.nodes.iter().find(|n| n.name == "W").unwrap();
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == owner.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Instantiates))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(refs, [("Widget", 1, source.find("new()").unwrap() as u32)]);
}

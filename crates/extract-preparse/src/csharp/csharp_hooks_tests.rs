// codechi:test rit
use super::CsharpExtractor;
use ::extract_base::tree_sitter::{LanguageHooks, WalkSource};
use ::shared::NodeKind;

fn parse(source: &str) -> ::tree_sitter::Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("csharp").unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}

#[test]
fn zut_preparse_blanks_directives_without_moving_offsets() {
    let source = "#if X\nclass A {}\n#elif Y\nclass B {}\n#else\nclass C {}\n#endif\n";
    let expected = "     \nclass A {}\n       \nclass B {}\n     \nclass C {}\n      \n";
    assert_eq!(CsharpExtractor.pre_parse(source, "A.cs"), expected);
}

#[test]
fn zut_record_classification_distinguishes_struct_keyword() {
    let tree = parse("record A; record struct B; class C {}\n");
    let root = tree.root_node();
    assert_eq!(CsharpExtractor.classify_class(root.named_child(0).unwrap()), NodeKind::Class);
    assert_eq!(CsharpExtractor.classify_class(root.named_child(1).unwrap()), NodeKind::Struct);
    assert_eq!(CsharpExtractor.classify_class(root.named_child(2).unwrap()), NodeKind::Class);
}

#[test]
fn zut_file_scoped_namespace_extracts_name() {
    for (source, expected) in [("namespace A.B;", "A.B"), ("namespace A;", "A")] {
        let tree = parse(source);
        let node = tree.root_node().named_child(0).unwrap();
        assert_eq!(CsharpExtractor.extract_package(node, &WalkSource::utf8(source)).as_deref(), Some(expected));
    }
}

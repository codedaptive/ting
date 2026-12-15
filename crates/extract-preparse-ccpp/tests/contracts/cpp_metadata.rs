//! Fork c-cpp.ts:535-562 and 2993-3045 at 4fdda779, C++ metadata hooks.

use extract_preparse_ccpp::CppExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared_model::Visibility;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn constructor_signatures_include_parameters_and_prototype_semicolon() {
    let source = "class Widget { public: Widget(int size); virtual int read() = 0; int plain(); }; Widget::Widget(int size) {} int regular() {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let body = root.named_child(0).unwrap().child_by_field_name("body").unwrap();
    let mut cursor = body.walk();
    let members: Vec<_> = body.named_children(&mut cursor).filter(|n| n.kind() != "access_specifier").collect();
    assert_eq!(CppExtractor.signature(members[0], &WalkSource::utf8(source)).as_deref(), Some("(int size);"));
    assert_eq!(CppExtractor.signature(root.named_child(1).unwrap(), &WalkSource::utf8(source)).as_deref(), Some("(int size)"));
    assert_eq!(CppExtractor.signature(root.named_child(2).unwrap(), &WalkSource::utf8(source)), None);
    assert_eq!(CppExtractor.signature(members[1], &WalkSource::utf8(source)), None);
    assert_eq!(CppExtractor.visibility_in(members[1], &WalkSource::utf8(source)), Some(Visibility::Public));
    assert_eq!(CppExtractor.visibility_in(root, &WalkSource::utf8(source)), None);
    assert!(CppExtractor.is_abstract_in(members[1], &WalkSource::utf8(source)));
    assert!(!CppExtractor.is_abstract_in(members[2], &WalkSource::utf8(source)));
    assert_eq!(CppExtractor.return_type(root.named_child(2).unwrap(), &WalkSource::utf8(source)), None);
    assert_eq!(CppExtractor.return_type(root.named_child(1).unwrap(), &WalkSource::utf8(source)), None);
}

#[test]
fn visibility_uses_the_first_access_specifier_in_the_body() {
    for (access, expected) in [("public", Visibility::Public), ("private", Visibility::Private), ("protected", Visibility::Protected)] {
        let source = format!("class W {{ {access}: int x; public: int y; }};");
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
        let tree = parser.parse(&source, None).unwrap();
        let body = tree.root_node().named_child(0).unwrap().child_by_field_name("body").unwrap();
        let mut cursor = body.walk();
        let member = body.named_children(&mut cursor).find(|n| n.kind() == "field_declaration").unwrap();
        assert_eq!(CppExtractor.visibility_in(member, &WalkSource::utf8(&source)), Some(expected));
    }
}

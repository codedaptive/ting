// codechi:test rit
//! Fork c-cpp.ts:2962-2970 at 4fdda779, isCppConstructorDeclaration.

use super::is_cpp_constructor_declaration::is_cpp_constructor_declaration;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn only_a_matching_untyped_class_member_prototype_is_a_constructor() {
    let source = "class Widget { Widget(int size); int f(); Other(); }; void free_function() {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let body = root.named_child(0).unwrap().child_by_field_name("body").unwrap();
    assert!(is_cpp_constructor_declaration(body.named_child(0).unwrap(), &WalkSource::utf8(source)));
    assert!(!is_cpp_constructor_declaration(body.named_child(1).unwrap(), &WalkSource::utf8(source)));
    assert!(!is_cpp_constructor_declaration(body.named_child(2).unwrap(), &WalkSource::utf8(source)));
    assert!(!is_cpp_constructor_declaration(root.named_child(1).unwrap(), &WalkSource::utf8(source)));
    assert!(!is_cpp_constructor_declaration(root, &WalkSource::utf8(source)));
}

// codechi:test rit
//! Fork c-cpp.ts:391-400 at 4fdda779, cppDefinedName.

use super::cpp_defined_name::cpp_defined_name;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn name_omits_specialization_arguments_but_preserves_ordinary_names() {
    let source = "template <> void Swap<Foo>() {} void plain() {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let special = root.named_child(0).unwrap().named_child(1).unwrap().child_by_field_name("declarator").unwrap().child_by_field_name("declarator").unwrap();
    let plain = root.named_child(1).unwrap().child_by_field_name("declarator").unwrap().child_by_field_name("declarator").unwrap();
    assert_eq!(cpp_defined_name(special, &WalkSource::utf8(source)), "Swap");
    assert_eq!(cpp_defined_name(plain, &WalkSource::utf8(source)), "plain");
}

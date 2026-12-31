// codechi:test rit
//! Fork c-cpp.ts:354-377 at 4fdda779, cppWrittenClassParts.

use super::cpp_written_class_parts::cpp_written_class_parts;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn scoped_nested_types_drop_template_arguments_but_specializations_do_not_claim_the_template() {
    let source = "struct SkipList<Key, Comparator>::Node {}; struct fmt::formatter<Foo> {}; struct Plain {};";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let ty = |i| root.named_child(i).unwrap();
    assert_eq!(cpp_written_class_parts(ty(0), &WalkSource::utf8(source)), Some(vec!["SkipList".to_string(), "Node".to_string()]));
    assert_eq!(cpp_written_class_parts(ty(1), &WalkSource::utf8(source)), None);
    assert_eq!(cpp_written_class_parts(ty(2), &WalkSource::utf8(source)), None);
    assert_eq!(cpp_written_class_parts(root, &WalkSource::utf8(source)), None);
}

// codechi:test rit
//! Fork c-cpp.ts:459-562 at 4fdda779, extractCppReturnType.

use super::extract_cpp_return_type::extract_cpp_return_type;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn returns_named_types_and_discards_builtin_or_missing_types() {
    let source = "Widget *make() {} int count() {} void noop() {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    assert_eq!(extract_cpp_return_type(root.named_child(0).unwrap(), &WalkSource::utf8(source)).as_deref(), Some("Widget"));
    assert_eq!(extract_cpp_return_type(root.named_child(1).unwrap(), &WalkSource::utf8(source)), None);
    assert_eq!(extract_cpp_return_type(root.named_child(2).unwrap(), &WalkSource::utf8(source)), None);
    assert_eq!(extract_cpp_return_type(root, &WalkSource::utf8(source)), None);
}

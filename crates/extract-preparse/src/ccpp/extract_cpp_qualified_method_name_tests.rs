// codechi:test rit
//! Fork c-cpp.ts:402-413 at 4fdda779, extractCppQualifiedMethodName.

use super::extract_cpp_qualified_method_name::extract_cpp_qualified_method_name;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn reads_the_last_qualified_method_component() {
    let source = "void ns::Foo::bar() {} void free_function(const std::string& x) {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    assert_eq!(extract_cpp_qualified_method_name(root.named_child(0).unwrap(), &WalkSource::utf8(source)).as_deref(), Some("bar"));
    assert_eq!(extract_cpp_qualified_method_name(root.named_child(1).unwrap(), &WalkSource::utf8(source)), None);
    assert_eq!(extract_cpp_qualified_method_name(root, &WalkSource::utf8(source)), None);
}

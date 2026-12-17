// codechi:test rit
//! Fork c-cpp.ts:431-456 at 4fdda779, extractCppReceiverType.

use super::extract_cpp_receiver_type::extract_cpp_receiver_type;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn qualified_methods_have_receivers_but_free_functions_do_not() {
    let source = "void ns::Foo::bar() {} void free_function(const std::string& x) {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    assert_eq!(extract_cpp_receiver_type(root.named_child(0).unwrap(), &WalkSource::utf8(source)).as_deref(), Some("ns::Foo"));
    assert_eq!(extract_cpp_receiver_type(root.named_child(1).unwrap(), &WalkSource::utf8(source)), None);
    assert_eq!(extract_cpp_receiver_type(root, &WalkSource::utf8(source)), None);
}

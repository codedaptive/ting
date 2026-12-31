// codechi:test rit
//! Fork c-cpp.ts:526-552 at 4fdda779, isCppPureVirtualMethodDecl.

use super::is_cpp_pure_virtual_method_decl::is_cpp_pure_virtual_method_decl;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn pure_specifier_is_distinguished_from_data_and_default_arguments() {
    let source = "class C { virtual int read(int key) = 0; virtual int *ptr() = 0; int f(int x = 0); int value = 0; int g(); };";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let class = root.named_child(0).unwrap();
    let body = class.child_by_field_name("body").unwrap();
    for (index, expected) in [true, true, false, false, false].into_iter().enumerate() {
        assert_eq!(is_cpp_pure_virtual_method_decl(body.named_child(index).unwrap(), &WalkSource::utf8(source)), expected);
    }
    assert!(!is_cpp_pure_virtual_method_decl(root, &WalkSource::utf8(source)));
}

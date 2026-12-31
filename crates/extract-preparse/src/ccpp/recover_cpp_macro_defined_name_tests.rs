// codechi:test rit
//! Fork c-cpp.ts:309-352 at 4fdda779, recoverCppMacroDefinedName.

use super::recover_cpp_macro_defined_name::recover_cpp_macro_defined_name;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn only_unambiguous_macro_definitions_recover_a_lowercase_name() {
    let source = "DEFINE_FLASH_FORWARD_KERNEL(flash_fwd_kernel, bool dropout) {} TEST_F(Fixture, Name) {} TEST(name, int value) {} DEFINE_FN(UPPER, int value) {} DEFINE_FN(name) {} DEFINE_FN(int value, int other) {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    assert_eq!(recover_cpp_macro_defined_name(root.named_child(0).unwrap(), &WalkSource::utf8(source)).as_deref(), Some("flash_fwd_kernel"));
    for index in 1..6 {
        assert_eq!(recover_cpp_macro_defined_name(root.named_child(index).unwrap(), &WalkSource::utf8(source)), None);
    }
    assert_eq!(recover_cpp_macro_defined_name(root, &WalkSource::utf8(source)), None);
}

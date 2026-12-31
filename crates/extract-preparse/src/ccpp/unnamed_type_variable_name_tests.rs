// codechi:test rit
//! Fork c-cpp.ts:208-225 and __tests__/c-cpp-declaration-types.test.ts at 4fdda779.

use super::unnamed_type_variable_name::unnamed_type_variable_name;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn unnamed_definitions_take_the_first_variable_name() {
    let source = "static struct { int argc; } SPT; struct { int x; } *first_point, second_point; union { int i; } scratch; enum { IDLE } mode; struct Named { int x; } named; struct { int x; } make(void);";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    for (index, expected) in [Some("SPT"), Some("first_point"), Some("scratch"), Some("mode"), None, None].into_iter().enumerate() {
        let declaration = root.named_child(index).unwrap();
        let ty = declaration.child_by_field_name("type").unwrap();
        assert_eq!(unnamed_type_variable_name(ty, &WalkSource::utf8(source)).as_deref(), expected);
    }
}

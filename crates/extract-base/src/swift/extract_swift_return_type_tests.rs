// codechi:test zit
// Fork 4fdda779: src/extraction/languages/swift.ts:5-40.
use super::extract_swift_return_type::extract_swift_return_type;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_return_type_uses_last_dotted_name_and_unwraps_optional() {
    for (ty, expected) in [("KF.Builder?", Some("Builder")), ("Array<Foo>", Some("Array")),
        ("Void", None), ("[Foo]", None)] {
        let source = format!("func f() -> {ty} {{ fatalError() }}");
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&::kernel::langs::grammar_for("swift").unwrap()).unwrap();
        let tree = parser.parse(&source, None).unwrap();
        assert_eq!(extract_swift_return_type(tree.root_node().named_child(0).unwrap(), &WalkSource::utf8(&source)).as_deref(), expected, "{ty}");
    }
}

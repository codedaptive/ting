// codechi:test zit
// Fork 4fdda779: src/extraction/languages/rust.ts:151-188.
use super::RustExtractor;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_receiver_is_the_enclosing_impl_target_not_its_trait() {
    let source = "impl<T> Trait for module::Box<T> { fn run(&self) {} }";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("rust").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let implementation = tree.root_node().named_child(0).unwrap();
    let method = implementation.child_by_field_name("body").unwrap().named_child(0).unwrap();
    assert_eq!(RustExtractor::default().receiver_type(method, &WalkSource::utf8(source)).as_deref(), Some("Box"));
}

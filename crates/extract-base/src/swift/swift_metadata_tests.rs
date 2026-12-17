// codechi:test zit
// Fork 4fdda779: src/extraction/languages/swift.ts:164-204.
use super::SwiftExtractor;
use crate::tree_sitter::MetadataHooks;
use ::shared::Visibility;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_swift_visibility_defaults_internal_and_fileprivate_is_private() {
    for (source, expected) in [("func f() {}", Visibility::Internal),
        ("public func f() {}", Visibility::Public), ("fileprivate func f() {}", Visibility::Private)] {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&::kernel::langs::grammar_for("swift").unwrap()).unwrap();
        let tree = parser.parse(source, None).unwrap();
        assert_eq!(SwiftExtractor::default().visibility_in(tree.root_node().named_child(0).unwrap(), &WalkSource::utf8(source)), Some(expected));
    }
}

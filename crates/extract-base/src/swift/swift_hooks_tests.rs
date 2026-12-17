// codechi:test zit
// Fork 4fdda779: src/extraction/languages/swift.ts:126-158.
use super::SwiftExtractor;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_nested_extension_uses_the_last_type_component() {
    let source = "extension KF.Builder {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("swift").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert_eq!(SwiftExtractor::default().resolve_name(tree.root_node().named_child(0).unwrap(), &WalkSource::utf8(source)).as_deref(), Some("Builder"));
}

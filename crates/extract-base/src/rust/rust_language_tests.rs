// codechi:test zit
// Fork 4fdda779: src/extraction/languages/rust.ts:102-131.
use super::RustExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::NodeKind;

#[test]
fn frey_sibling_trait_methods_and_unit_structs_are_mapped() {
    let extractor = RustExtractor::default();
    assert!(extractor.function_types().contains(&"function_signature_item"));
    assert!(extractor.method_types().contains(&"function_signature_item"));
    assert!(extractor.struct_types().contains(&"struct_item"));
    assert!(extractor.options().allow_bodiless_struct);
    assert_eq!(extractor.options().interface_kind, Some(NodeKind::Trait));
}

// codechi:test zit
// Fork 4fdda779: src/extraction/languages/swift.ts:107-126.
use super::SwiftExtractor;
use crate::tree_sitter::LanguageExtractor;

#[test]
fn frey_sibling_swift_maps_functions_protocols_and_enum_entries() {
    let extractor = SwiftExtractor::default();
    assert_eq!(extractor.function_types(), &["function_declaration"]);
    assert_eq!(extractor.interface_types(), &["protocol_declaration"]);
    assert_eq!(extractor.enum_member_types(), &["enum_entry"]);
    assert_eq!(extractor.params_field(), "parameter");
}

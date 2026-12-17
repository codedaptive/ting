// codechi:test rit
use super::objc_property_name::objc_property_name;
use super::test_support::{map_all, with_first};
use ::extract_base::tree_sitter::WalkSource;

// objc.ts extractObjcPropertyName: a plain and a pointer declarator both end in the property's identifier.
#[test]
fn zut_property_names_come_from_declarators() {
    let source = "@interface T : NSObject\n@property (nonatomic) int runs;\n@property (nonatomic, copy) NSString *title;\n@end\n";
    let names = map_all(source, "property_declaration", |n| objc_property_name(n, &WalkSource::utf8(source)));
    assert_eq!(names, [Some("runs".to_string()), Some("title".to_string())]);
}

// objc.ts: any other node is no property.
#[test]
fn zut_other_nodes_have_no_property_name() {
    let source = "int count;\n";
    assert_eq!(with_first(source, "declaration", |n| objc_property_name(n, &WalkSource::utf8(source))), None);
}

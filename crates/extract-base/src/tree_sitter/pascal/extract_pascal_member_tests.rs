// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node};
use ::shared::NodeKind;

// tree-sitter.ts:9026-9044, 9046-9053: a class's fields and properties, through its visibility sections.
#[test]
fn fields_and_properties_in_visibility_sections_belong_to_their_class() {
    let result = extract("unit Test;\ninterface\ntype\n  TFoo = class\n  private\n    FCount: Integer;\n  public\n    property Count: Integer read FCount;\n  end;\nimplementation\nend.");
    let class = node(&result, NodeKind::Class, "TFoo", 4, 9);
    let field = node(&result, NodeKind::Field, "TFoo::FCount", 6, 6);
    let property = node(&result, NodeKind::Property, "TFoo::Count", 8, 8);
    assert_eq!((field.name.as_str(), property.name.as_str()), ("FCount", "Count"));
    contains(&result, class, field);
    contains(&result, class, property);
}

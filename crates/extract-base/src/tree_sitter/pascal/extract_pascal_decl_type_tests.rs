// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node};
use ::shared::NodeKind;

const TYPES: &str = "unit Test;\ninterface\ntype\n  TChild = class\n  end;\n  ILogger = interface\n  end;\n  TColor = (clRed, clGreen, clBlue);\n  TUserName = string;\nimplementation\nend.";

// extraction.test.ts:5631
#[test]
fn pascal_class_declaration_has_its_name_and_range() {
    let result = extract(TYPES);
    assert_eq!(node(&result, NodeKind::Class, "TChild", 4, 5).name, "TChild");
}

// extraction.test.ts:5683
#[test]
fn pascal_interface_declaration_has_its_name_and_range() {
    let result = extract(TYPES);
    assert_eq!(node(&result, NodeKind::Interface, "ILogger", 6, 7).name, "ILogger");
}

// extraction.test.ts:5723
#[test]
fn pascal_enum_contains_its_members() {
    let result = extract(TYPES);
    let colour = node(&result, NodeKind::Enum, "TColor", 8, 8);
    assert_eq!(colour.name, "TColor");
    for name in ["clRed", "clGreen", "clBlue"] {
        let member = node(&result, NodeKind::EnumMember, &format!("TColor::{name}"), 8, 8);
        assert_eq!(member.name, name);
        contains(&result, colour, member);
    }
}

// extraction.test.ts:5762
#[test]
fn pascal_type_alias_has_its_name_and_range() {
    let result = extract(TYPES);
    assert_eq!(node(&result, NodeKind::TypeAlias, "TUserName", 9, 9).name, "TUserName");
}

// extraction.test.ts:5667
#[test]
fn pascal_record_is_a_class_with_its_fields() {
    let result = extract("unit Test;\ninterface\ntype\n  TPoint = record\n    X: Double;\n    Y: Double;\n  end;\nimplementation\nend.");
    let record = node(&result, NodeKind::Class, "TPoint", 4, 7);
    for (name, line) in [("X", 5), ("Y", 6)] {
        let field = node(&result, NodeKind::Field, &format!("TPoint::{name}"), line, line);
        assert_eq!(field.name, name);
        contains(&result, record, field);
    }
}

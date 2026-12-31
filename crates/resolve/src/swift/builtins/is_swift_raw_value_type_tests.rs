// codechi:test zut
//! The raw-value types of an enum.

use super::is_swift_raw_value_type;

#[test]
fn the_stdlib_scalars_are_raw_value_types() {
    for name in [
        "String",
        "Character",
        "Bool",
        "Int",
        "Int64",
        "UInt8",
        "Double",
        "Float",
        "Float16",
        "Float80",
    ] {
        assert!(is_swift_raw_value_type(name), "{name}");
    }
}

#[test]
fn project_types_and_other_stdlib_types_are_not() {
    for name in ["Data", "Date", "URL", "Error", "string", "Self"] {
        assert!(!is_swift_raw_value_type(name), "{name}");
    }
}

//! `SWIFT_RAW_VALUE_TYPES`: the stdlib types an enum names as its raw value type.

/// Swift's raw-value types by their stdlib names: String, Character, Bool, and the integer and floating-point
/// families. Each is a stdlib struct, and an enum inherits from no class and nothing conforms to a struct, so an entry of
/// an enum's inheritance clause naming one of them is the enum's raw type (`enum K: String`), never a supertype. That
/// holds wherever the entry sits in the clause, so no position data is needed to tell it apart.
pub(crate) const SWIFT_RAW_VALUE_TYPES: [&str; 17] = [
    "String",
    "Character",
    "Bool",
    "Int",
    "Int8",
    "Int16",
    "Int32",
    "Int64",
    "UInt",
    "UInt8",
    "UInt16",
    "UInt32",
    "UInt64",
    "Double",
    "Float",
    "Float16",
    "Float80",
];

//! Grammar node kinds shared by TypeScript, TSX, JavaScript and ArkTS.

pub const FUNCTION: &[&str] = &[
    "function_declaration",
    "generator_function_declaration",
    "arrow_function",
    "function_expression",
    "generator_function",
];
pub const CLASS: &[&str] = &["class_declaration", "abstract_class_declaration", "class"];
pub const METHOD: &[&str] = &[
    "method_definition",
    "public_field_definition",
    "method_signature",
    "abstract_method_signature",
];
pub const PROPERTY: &[&str] = &["property_signature"];
pub const INTERFACE: &[&str] = &["interface_declaration"];
pub const ENUM: &[&str] = &["enum_declaration"];
pub const ENUM_MEMBER: &[&str] = &["property_identifier", "enum_assignment"];
pub const TYPE_ALIAS: &[&str] = &["type_alias_declaration"];
pub const IMPORT: &[&str] = &["import_statement"];
pub const CALL: &[&str] = &["call_expression"];
pub const VARIABLE: &[&str] = &["lexical_declaration", "variable_declaration"];

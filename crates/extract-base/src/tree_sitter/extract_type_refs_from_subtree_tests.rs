// codechi:test zit
use super::{callable_test_support::CallableFixture, extract_tree_sitter};

#[test]
fn nested_generic_union_and_array_types_keep_leaf_positions_in_utf16() {
    let source = "/* 😀 */ function run(input: Map<Key, Value[] | Other>) {}";
    let result = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    assert_eq!(
        result
            .unresolved_references
            .iter()
            .map(|r| (r.reference_name.as_str(), r.line, r.column))
            .collect::<Vec<_>>(),
        [
            ("Map", 1, 29),
            ("Key", 1, 33),
            ("Value", 1, 38),
            ("Other", 1, 48)
        ]
    );
}

#[test]
fn the_complete_case_sensitive_builtin_table_never_becomes_type_references() {
    // Pinned BUILTIN_TYPE_NAMES, including names TS parses as identifiers rather than predefined types.
    let builtins = [
        "string",
        "number",
        "boolean",
        "void",
        "null",
        "undefined",
        "never",
        "any",
        "unknown",
        "object",
        "symbol",
        "bigint",
        "true",
        "false",
        "str",
        "bool",
        "i8",
        "i16",
        "i32",
        "i64",
        "i128",
        "isize",
        "u8",
        "u16",
        "u32",
        "u64",
        "u128",
        "usize",
        "f32",
        "f64",
        "char",
        "int",
        "long",
        "short",
        "byte",
        "float",
        "double",
        "int8",
        "int16",
        "int32",
        "int64",
        "uint8",
        "uint16",
        "uint32",
        "uint64",
        "float32",
        "float64",
        "complex64",
        "complex128",
        "rune",
        "error",
        "Int",
        "Long",
        "Short",
        "Byte",
        "Float",
        "Double",
        "Boolean",
        "Char",
        "Unit",
        "String",
        "Any",
        "AnyRef",
        "AnyVal",
        "Nothing",
        "Null",
    ];
    let source = format!(
        "function run(input: {} | STRING | Bool) {{}}",
        builtins.join(" | ")
    );
    let result = extract_tree_sitter("test.ts", &source, &CallableFixture::default());
    assert_eq!(
        result
            .unresolved_references
            .iter()
            .map(|r| r.reference_name.as_str())
            .collect::<Vec<_>>(),
        ["STRING", "Bool"]
    );
}

//! `vb_builtin_keyword`: the keyword of a VB.NET built-in type.

/// The VB.NET keyword a lowercased built-in type name stands for, by keyword or by .NET name (`int32` is
/// `integer`); `None` for any other name (fork `VB_BUILTIN_TYPES`, vbnet-receivers.ts:72-78).
pub(crate) fn vb_builtin_keyword(lower: &str) -> Option<&'static str> {
    Some(match lower {
        "boolean" => "boolean",
        "byte" => "byte",
        "char" => "char",
        "date" | "datetime" => "date",
        "decimal" => "decimal",
        "double" => "double",
        "integer" | "int32" => "integer",
        "long" | "int64" => "long",
        "object" => "object",
        "sbyte" => "sbyte",
        "short" | "int16" => "short",
        "single" => "single",
        "string" => "string",
        "uinteger" | "uint32" => "uinteger",
        "ulong" | "uint64" => "ulong",
        "ushort" | "uint16" => "ushort",
        _ => return None,
    })
}

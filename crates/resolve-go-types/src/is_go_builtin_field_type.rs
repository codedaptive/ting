//! `is_go_builtin_field_type`: Go's predeclared types and type keywords.

/// Whether `name` is a Go builtin or primitive type, or a type keyword (`chan`, `map`, `func`, `struct`,
/// `interface`), none of which can carry a project method (fork `GO_BUILTIN_FIELD_TYPES`,
/// `src/resolution/name-matcher.ts:29187-29194`).
pub fn is_go_builtin_field_type(name: &str) -> bool {
    matches!(
        name,
        "string" | "bool" | "byte" | "rune" | "error" | "any"
            | "int" | "int8" | "int16" | "int32" | "int64"
            | "uint" | "uint8" | "uint16" | "uint32" | "uint64" | "uintptr"
            | "float32" | "float64" | "complex64" | "complex128"
            | "chan" | "map" | "func" | "struct" | "interface"
    )
}

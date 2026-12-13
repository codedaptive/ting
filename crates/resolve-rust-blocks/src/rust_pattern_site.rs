//! `RustPatternSite`: where a bound name sits in a tuple-struct, variant or struct pattern.

/// Where a name sits in a pattern (the fork's `RustPatternSite`): `Commands::Build(opts)`, `Point { x, .. }`.
#[derive(Debug, Clone, PartialEq)]
pub struct RustPatternSite {
    /// The pattern's path as written: `Commands::Build`, `Self::Text`, `Some`; `""` for a tuple's own `(a, b)`.
    pub path: String,
    /// The name's position among a tuple pattern's fields.
    pub index: Option<usize>,
    /// The field a struct pattern binds the name from.
    pub field: Option<String>,
}

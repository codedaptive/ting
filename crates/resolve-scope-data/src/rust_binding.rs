//! `RustBinding`: a local name, where it is visible and what the source writes of its type.

use crate::rust_binding_kind::RustBindingKind;
use crate::rust_pattern_site::RustPatternSite;

/// A name a function binds (the fork's `RustBinding`): visible from `from` up to, not including, `to`.
#[derive(Debug, Clone, PartialEq)]
pub struct RustBinding {
    /// Offset of the bound name.
    pub at: usize,
    pub kind: RustBindingKind,
    pub from: usize,
    pub to: usize,
    /// The type written for it (a parameter's or a `let`'s) when its pattern is the name alone.
    pub ty: Option<String>,
    /// A `let`'s value, when its pattern is the name alone and it writes no type.
    pub init: Option<String>,
    /// The pattern around the name, when it is bound inside a tuple-struct, variant or struct pattern.
    pub site: Option<RustPatternSite>,
    /// What an `if let`, `while let`, `let … else` or `match` pattern is matched against, or what a `for` iterates.
    pub scrutinee: Option<String>,
}

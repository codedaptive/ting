//! `TypedOwner`: what `rust_typed_owner` finds of a path's next-to-last segment.

use resolve_rust_items::RustVisibleUse;

/// What `rust_typed_owner` finds of a path's next-to-last segment.
#[derive(Debug)]
pub(crate) struct TypedOwner {
    /// The segment is a type (CamelCase; Rust names its modules in snake_case), outside a `use`'s path.
    pub typed: bool,
    /// A typed path of two segments: the type written alone.
    pub lone_type: bool,
    /// For a type written alone, the `use`s that bind it where the path is written.
    pub owner_use: Option<RustVisibleUse>,
}

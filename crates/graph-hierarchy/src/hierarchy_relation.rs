//! `HierarchyRelation`: how a subtype is tied to the type above it.

/// The kind of the edge that ties a type to its supertype.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HierarchyRelation {
    /// An `extends` edge.
    Extends,
    /// An `implements` edge.
    Implements,
}

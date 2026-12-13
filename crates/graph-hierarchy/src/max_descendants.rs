//! `MAX_DESCENDANTS`: the most subtypes the downward walk materialises.

/// Subtypes returned across the whole downward walk. A framework base class can have thousands; this bound stops
/// the query from walking them, and `TypeHierarchy::bounded` says when it bit, so a capped fan never reads as a
/// complete one.
pub const MAX_DESCENDANTS: usize = 400;

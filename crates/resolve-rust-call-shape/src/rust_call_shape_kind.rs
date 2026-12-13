//! `RustCallShapeKind`: original-source syntax that constrains a shared Rust name match.

/// The Rust half of the fork's `rustGoCallShape` result. Chained receivers have arguments and macro markers removed;
/// the tuple sentinel `()` cannot name any project's method owner.
#[derive(Debug, PartialEq, Eq)]
pub enum RustCallShapeKind {
    Path,
    Bare,
    Chained(String),
}

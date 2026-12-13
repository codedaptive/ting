//! `RustBindingKind`: what binds a local name.

/// The form that binds a local (the fork's `RustBinding.kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RustBindingKind {
    /// A function's parameter.
    Param,
    /// A closure's parameter.
    Closure,
    /// A `let` statement (`let … else` too).
    Let,
    /// An `if let` / `while let` condition.
    Cond,
    /// A `for` loop's pattern.
    For,
    /// A `match` arm's pattern.
    Arm,
}

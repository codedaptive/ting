//! The `InlineReason` enum: one reason a function cannot be inlined.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// SPEC rule 64's reasons 1 to 4 and 6, in the contract's order. Reason 5 (an argument with side effects) is not
/// here: the tools zone applies it to each call site from `arg_side_effects`' flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineReason {
    /// Reason 1.
    Defer,
    /// Reason 2.
    Spawn,
    /// Reason 3.
    Captures,
    /// Reason 4.
    MultiReturn,
    /// Reason 6.
    NotSingleStatement,
}

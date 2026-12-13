//! The `ExpressionForm` enum: how one parse-node kind bears on whether an argument has side effects.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// How a node kind bears on side effects (SPEC rule 64, reason 5); `side_effect_free` acts on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExpressionForm {
    /// A literal, a name or path, or a piece of one: free of side effects, whatever it holds.
    Plain,
    /// An operator, field, index, borrow or string with interpolations: free of side effects when every named child
    /// other than a comment is.
    Operands,
    /// Free of side effects when the child in this field is, as a Rust cast's `value` or a Python keyword's `value`.
    Field(&'static str),
    /// Anything else: a call, `await`, an assignment, `yield`, a closure, a tuple, a block and so on.
    Effectful,
}

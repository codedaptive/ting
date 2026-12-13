//! The `InlineBody` struct: what an inlinable function's body is made of.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

use super::InlineParam;

/// The body and parameters of a function whose body is a single statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineBody {
    /// The one expression returned, or the one expression statement, as written, without `return` and without a
    /// trailing `;`.
    pub body: String,
    /// The parameters, in order.
    pub params: Vec<InlineParam>,
}

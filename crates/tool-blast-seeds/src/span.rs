//! `Span`: a symbol with its line bounds, as seeding compares them.

use tool_support::queries_shared::BlastNode;

/// A symbol and the first and last line of its span (the fork's `Span`, blast.ts:155).
#[derive(Debug, Clone)]
pub(crate) struct Span {
    pub(crate) node: BlastNode,
    pub(crate) start: u32,
    pub(crate) end: u32,
}

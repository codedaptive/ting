//! `GoChainLinkKind`: what one link of a Go expression chain is.

/// The fork's `GoChainLink.kind` (`src/resolution/name-matcher.ts:26642-26643`): the chain's operand, a selector, a
/// type assertion, a call, an index, or a composite literal's braces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoChainLinkKind {
    Operand,
    Select,
    Assert,
    Call,
    Index,
    Composite,
}

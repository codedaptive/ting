//! `GoChainLink`: one link of a Go expression chain.

use crate::go_chain_link_kind::GoChainLinkKind;

/// One link `go_chain_links` reads (fork `GoChainLink`, `src/resolution/name-matcher.ts:26642-26646`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoChainLink {
    pub kind: GoChainLinkKind,
    /// An operand's or selector's name, an assertion's type, what a call's, an index's or a composite literal's
    /// brackets hold.
    pub text: String,
}

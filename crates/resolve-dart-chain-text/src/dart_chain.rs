//! `DartChain`: a Dart chain as read back from one of its links.

use crate::dart_chain_head::DartChainHead;
use crate::dart_chain_link::DartChainLink;

/// A Dart chain (fork `DartChain`, `name-matcher.ts:5439`): its head, then its links in the order they are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DartChain {
    pub head: DartChainHead,
    pub links: Vec<DartChainLink>,
}

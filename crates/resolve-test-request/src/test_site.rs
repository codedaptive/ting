//! `TestSite`: a test's request with a readable path (fork 4fdda779, tier-synthesizer.ts:946-954).

use ::shared_model::Node;

/// A request a test makes, with the node it is made from (4fdda779 :946-954).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TestSite {
    /// The enclosing method or function, or the file node for a top-level call (a Pest closure).
    pub(crate) from: Node,
    /// 1-based line of the call.
    pub(crate) line: u32,
    /// The call's offset from its line start, in UTF-16 units as the fork counts.
    pub(crate) column: u32,
    /// The call as written.
    pub(crate) callee: String,
    /// The upper-cased method.
    pub(crate) method: String,
    /// The path's segments, holes as `*`.
    pub(crate) segs: Vec<String>,
    /// The path as the edge's `href` shows it.
    pub(crate) display: String,
}

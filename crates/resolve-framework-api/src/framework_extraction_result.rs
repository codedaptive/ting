//! The nodes and references frameworks extract from one file, and the frameworks whose extraction failed.

use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

#[derive(Default)]
pub struct FrameworkExtractionResult {
    pub nodes: Vec<Node>,
    pub references: Vec<UnresolvedRef>,
    /// In `extract_frameworks`, one `(framework name, panic message)` per caught unwinding
    /// `extract` panic, in run order. Failures returned by an `extract` implementation are not merged.
    /// The message is the panic payload when it is a `&str` or `String`, otherwise `"panic"`.
    pub failures: Vec<(String, String)>,
}

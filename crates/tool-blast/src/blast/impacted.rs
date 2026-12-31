//! `Impacted`: a dependent the blast walk reached.

use tool_support::queries_shared::BlastNode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Impacted {
    pub node: BlastNode,
    pub relation: String,
    pub depth: u32,
    pub questionable: bool,
}

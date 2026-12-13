//! `SuspectEdge`: one suspect call edge into a target (fork `SuspectEdge`).

use super::SuspectFlag;

/// A listed call edge: its caller, where the call is, how the resolver bound it, and its flags in fork order.
#[derive(Debug, Clone, PartialEq)]
pub struct SuspectEdge {
    pub caller_id: String,
    pub caller_name: String,
    pub caller_file: String,
    /// The call's line; `None` when the edge has none.
    pub line: Option<u32>,
    /// The name the call used; `None` when the edge's metadata has none.
    pub ref_name: Option<String>,
    pub resolved_by: String,
    pub confidence: f64,
    pub flags: Vec<SuspectFlag>,
}

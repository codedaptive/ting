//! The edges `suspects` lists, rule 50's reference. A type with no behaviour has no sibling test;
//! read_suspect_edges' tests prove how it is filled.
use std::collections::HashSet;

/// Every edge of a suspects JSON answer, keyed two ways.
#[derive(Debug, Default, PartialEq)]
pub struct SuspectEdges {
    /// `(callerId, targetId)`: how an impact JSON edge (`source`, `target`) is matched.
    pub ids: HashSet<(String, String)>,
    /// `(callerName, targetName)`: how an explore text line `<source> → <target>` is matched.
    pub names: HashSet<(String, String)>,
}

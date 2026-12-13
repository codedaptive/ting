//! `BlastNode`: a graph node as the blast report shows it.

/// A graph node as the blast report shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlastNode {
    /// The node's id in the index.
    pub id: String,
    /// The node's name.
    pub name: String,
    /// The node's kind.
    pub kind: String,
    /// The path of the file the node is in.
    pub path: String,
    /// Line span in `L<start>-L<end>` notation.
    pub span: String,
}

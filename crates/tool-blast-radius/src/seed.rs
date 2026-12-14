//! `Seed`: a changed node the blast walk starts from.


/// A node the diff changed, from which the walk follows incoming edges.
use blast_store_api::BlastNode;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seed {
    /// The changed node.
    pub node: BlastNode,
    /// True for a file seed: a changed code line outside every symbol, a deletion that no symbol spans (a removed
    /// blank separator excepted), or a diff with no ranges. A file seed sits alongside the symbol seeds of the
    /// same file.
    pub whole_file: bool,
}

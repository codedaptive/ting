use super::NodePair;
use crate::{EdgeKey, ReferenceKey};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LayerHides {
    pub held_paths: Vec<String>,
    pub tombstones: Vec<String>,
    pub pairs: Vec<NodePair>,
    pub hidden_edges: Vec<EdgeKey>,
    pub hidden_references: Vec<ReferenceKey>,
}

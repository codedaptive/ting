use std::collections::BTreeMap;
use store::layer_file::{HeldPath, NodePair};

#[derive(Debug, Default, PartialEq)]
pub struct PathWrites {
    pub held: Vec<HeldPath>,
    pub tombstones: Vec<String>,
    pub pairs: BTreeMap<String, Vec<NodePair>>,
    pub unpaired_below: Vec<String>,
}

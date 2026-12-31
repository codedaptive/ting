use super::{BranchTip, OwnLayerKey};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Publication {
    Graph { graph_id: i64, branch_tips: Vec<BranchTip> },
    Generation { key: OwnLayerKey, generation: u64, chain: Vec<String> },
}

use std::path::PathBuf;

use crate::registry::OwnLayerKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackLayer {
    Plain(PathBuf),
    Graph { identity: String, branch: String },
    Own { key: OwnLayerKey, generation: u64 },
}
